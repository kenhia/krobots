//! The acceptance cases of the scout controller specification (scout-2
//! §12), on a bench: one XS spec scout of Swarm (gate 1, Crossroads) with
//! a view the test writes, moved by the simulator's own movement and
//! collision rules against the real field, and any friends the test
//! places. Every call runs the cached controller and the uncached
//! reference side by side and requires the same command and the same
//! declared state (§9), and lends a stream that fails the test if drawn
//! from (§1.4).

use super::*;
use crate::field::Field;
use crate::movement::Mobility;
use crate::reference;
use crate::sensing::published_blocks;
use krobots_api::catalogue::{Chassis, SizeClass};
use krobots_api::geom::Shape as FieldShape;
use krobots_api::helpers::heading_to;
use krobots_api::orders::ScoutOrder;
use krobots_api::sensing::{
    ContactId, KnownObstacle, KnownPad, Observation, ObstacleId, TeamLabel, UnitState,
};
use krobots_scout::{Node, ScoutController, ScoutState};

/// A stream that is never to be drawn from.
struct Forbidden;
impl Draws for Forbidden {
    fn next_u64(&mut self) -> u64 {
        panic!("the fixed scout controller drew from a stream")
    }
    fn unit_f64(&mut self) -> f64 {
        panic!("the fixed scout controller drew from a stream")
    }
}

/// A team of controllers that never run: the bench only borrows the
/// segment's roster, arena and mechanics.
struct Idle;
impl TeamProgram for Idle {
    fn name(&self) -> &str {
        "idle"
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        struct Still;
        impl Controller for Still {
            fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
                MoveCommand::default()
            }
        }
        Box::new(Still)
    }
}

/// One body on the bench: its roster position and body.
struct Placed {
    k: usize,
    body: Body,
}

struct Bench {
    t: u32,
    /// The scout's roster position.
    k: usize,
    field: Field,
    arena: Arena,
    roster: Vec<RosterEntry>,
    mechanics: Mechanics,
    picture: Picture,
    order: Order,
    /// The scout first, then any friends, which hold still.
    bodies: Vec<Placed>,
    /// Roster positions reported stunned, with their return tick.
    stunned: Vec<(usize, u32)>,
    /// Enemies observed active afresh on every tick, by contact.
    watched: Vec<(u32, Vec2)>,
    /// Enemy scouts (size XS) observed active afresh on every tick, by
    /// contact.
    watched_xs: Vec<(u32, Vec2)>,
    cached: ScoutController,
    uncached: ScoutController,
    /// Whether the last movement stopped the scout against something.
    stopped: bool,
    /// The last command.
    last: MoveCommand,
    /// Holds the scout at this point after every movement, keeping its
    /// speed: a scout making no progress that is not stopped.
    pinned: Option<Vec2>,
}

fn body(spec: &UnitSpec, pos: Vec2, heading: f64) -> Body {
    Body {
        pos,
        heading,
        speed: 0.0,
        energy: spec.energy_capacity,
        radius: spec.radius,
        mobility: Mobility::of(spec),
        velocity: Vec2::default(),
    }
}

impl Bench {
    /// Swarm's scout 0 at `pos`, heading `heading`, at rest on tick 1000
    /// (every pad open), with an empty picture and the order `order`.
    fn new(pos: Vec2, heading: f64, order: Order) -> Self {
        Self::scout(0, pos, heading, order)
    }

    /// Swarm's scout `k` (0 to 5) instead.
    fn scout(k: usize, pos: Vec2, heading: f64, order: Order) -> Self {
        Self::at(1000, k, pos, heading, order)
    }

    /// Swarm's scout `k` on tick `t`.
    fn at(t: u32, k: usize, pos: Vec2, heading: f64, order: Order) -> Self {
        let entry = |gate, entrant| TeamEntry {
            entrant,
            gate,
            roster: reference::swarm(),
            program: Box::new(Idle),
        };
        let s = Segment::new(
            Rules::ref9(),
            Field::crossroads(),
            vec![entry(1, 1), entry(2, 2)],
            1,
        )
        .expect("valid");
        let team = &s.teams[0];
        assert_eq!(team.entries[k].spec.kind, UnitKind::Scout);
        assert!(team.entries[k].deploys_on <= t);
        let setup = UnitSetup {
            roster_index: k,
            spec: &team.entries[k].spec,
            roster: &team.entries,
            arena: &team.arena,
            mechanics: &s.mechanics,
        };
        let cached = ScoutController::new(&setup);
        let uncached = ScoutController::uncached(&setup);
        let spec = &team.entries[k].spec;
        Self {
            t,
            k,
            field: Field::crossroads(),
            arena: team.arena,
            roster: team.entries.clone(),
            mechanics: s.mechanics.clone(),
            picture: Picture {
                contacts: Vec::new(),
                obstacles: Vec::new(),
                gates: Vec::new(),
                pads: Vec::new(),
                teams_seen: 0,
                reveals: Vec::new(),
                hit_reports: Vec::new(),
                broadcasts: Vec::new(),
            },
            order,
            bodies: vec![Placed {
                k,
                body: body(spec, pos, heading),
            }],
            stunned: Vec::new(),
            watched: Vec::new(),
            watched_xs: Vec::new(),
            cached,
            uncached,
            stopped: false,
            last: MoveCommand::default(),
            pinned: None,
        }
    }

    fn me(&self) -> &Body {
        &self.bodies[0].body
    }

    fn spec(&self) -> &UnitSpec {
        &self.roster[self.k].spec
    }

    /// Places friend `k` (a roster position) at `pos`, holding still.
    fn friend(&mut self, k: usize, pos: Vec2) {
        let b = body(&self.roster[k].spec, pos, 0.0);
        self.bodies.push(Placed { k, body: b });
    }

    /// Discovers the whole of Crossroads obstacle `number`.
    fn discover(&mut self, number: u32) {
        let o = self
            .field
            .obstacles
            .iter()
            .find(|o| o.number == number)
            .expect("an obstacle");
        let shape: &FieldShape = &o.shape;
        self.picture.obstacles.push(KnownObstacle {
            id: ObstacleId(number),
            blocks: published_blocks(shape),
        });
    }

    /// An enemy contact of size S observed at `pos` on tick `tick` in
    /// `state`.
    fn enemy(&mut self, id: u32, pos: Vec2, tick: u32, state: UnitState) {
        self.contact(id, pos, tick, state, SizeClass::S);
    }

    /// An enemy contact of size `size` observed at `pos` on tick `tick` in
    /// `state`.
    fn contact(&mut self, id: u32, pos: Vec2, tick: u32, state: UnitState, size: SizeClass) {
        self.picture.contacts.retain(|c| c.contact != ContactId(id));
        self.picture.contacts.push(Observation {
            contact: ContactId(id),
            pos,
            velocity: Vec2::default(),
            size,
            team: TeamLabel(1),
            state,
            tick,
        });
    }

    fn reports(&self) -> Vec<FriendlyReport> {
        self.roster
            .iter()
            .map(|e| {
                let k = e.roster_index;
                let status = if let Some(&(_, returns_on)) = self.stunned.iter().find(|s| s.0 == k)
                {
                    FriendStatus::Stunned { returns_on }
                } else if let Some(p) = self.bodies.iter().find(|p| p.k == k) {
                    FriendStatus::Active {
                        pos: p.body.pos,
                        heading: p.body.heading,
                        velocity: p.body.velocity,
                        ip: e.spec.ip,
                        energy: p.body.energy,
                        protected: false,
                        ready: Vec::new(),
                    }
                } else {
                    FriendStatus::Disabled { since: 0 }
                };
                FriendlyReport {
                    roster_index: k,
                    pad: e.pad,
                    status,
                }
            })
            .collect()
    }

    /// One controller call on the current tick: the cached controller and
    /// the uncached reference must agree on the command and the declared
    /// state.
    fn call(&mut self) -> MoveCommand {
        for (id, p) in self.watched.clone() {
            self.enemy(id, p, self.t, ACTIVE);
        }
        for (id, p) in self.watched_xs.clone() {
            self.contact(id, p, self.t, ACTIVE, SizeClass::XS);
        }
        let (mut cached, mut uncached) = (self.cached.clone(), self.uncached.clone());
        let (a, b) = self.with_view(|view| {
            (
                cached.command(view, &mut Forbidden),
                uncached.command(view, &mut Forbidden),
            )
        });
        (self.cached, self.uncached) = (cached, uncached);
        assert_eq!(
            (a.target_speed.to_bits(), a.turn.to_bits()),
            (b.target_speed.to_bits(), b.turn.to_bits()),
            "tick {}: cached {a:?}, uncached {b:?}",
            self.t
        );
        assert_eq!(
            self.cached.replay_state(),
            self.uncached.replay_state(),
            "tick {}",
            self.t
        );
        a
    }

    /// The command `c` would give on the current tick, without playing it
    /// (fresh enemy observations are not refreshed).
    fn probe(&self, c: &mut ScoutController) -> MoveCommand {
        self.with_view(|view| c.command(view, &mut Forbidden))
    }

    /// The scout's view on the current tick.
    fn with_view<R>(&self, f: impl FnOnce(&View) -> R) -> R {
        let team = self.reports();
        let b = &self.bodies[0].body;
        let view = View {
            tick: self.t,
            me: OwnUnit {
                roster_index: self.k,
                pos: b.pos,
                heading: b.heading,
                speed: b.speed,
                velocity: b.velocity,
                energy: b.energy,
                protected: false,
                ip: self.roster[self.k].spec.ip,
                pad: self.roster[self.k].pad,
            },
            spec: &self.roster[self.k].spec,
            team: &team,
            picture: &self.picture,
            arena: &self.arena,
            roster: &self.roster,
            mechanics: &self.mechanics,
            results: &[],
            order: &self.order,
            refused: None,
        };
        f(&view)
    }

    /// A controller for this scout resumed from `state`.
    fn resumed(&self, state: ScoutState) -> ScoutController {
        let setup = UnitSetup {
            roster_index: self.k,
            spec: &self.roster[self.k].spec,
            roster: &self.roster,
            arena: &self.arena,
            mechanics: &self.mechanics,
        };
        ScoutController::resumed(&setup, state)
    }

    /// Plays one tick: a call, then the simulator's movement against the
    /// real field (pads open), with the friends holding still.
    fn step(&mut self) -> MoveCommand {
        let c = self.call();
        self.last = c;
        self.advance(Some(c));
        c
    }

    /// Movement only: `None` for a scout that is not called (stunned).
    fn advance(&mut self, c: Option<MoveCommand>) {
        // Pads still to deploy on are closed (ref-6 §2.1).
        let radius = self.mechanics.params.launch_pad_radius;
        let closed = self
            .roster
            .iter()
            .filter(|e| e.deploys_on > self.t)
            .map(|e| Circle {
                centre: e.pad,
                radius,
            })
            .collect();
        let env = Surroundings::of(&self.field, closed);
        let mut bodies: Vec<Body> = self.bodies.iter().map(|p| p.body.clone()).collect();
        let mut commands = vec![Some(MoveCommand::default()); bodies.len()];
        commands[0] = c;
        let out = resolve_movement(&env, &mut bodies, &commands);
        self.stopped = !out[0].stopped_by.is_empty();
        for (p, b) in self.bodies.iter_mut().zip(bodies) {
            p.body = b;
        }
        if let Some(at) = self.pinned {
            self.bodies[0].body.pos = at;
        }
        self.t += 1;
    }

    /// Plays until `done` holds after a tick, at most `limit` ticks;
    /// returns the ticks played.
    fn run(&mut self, limit: u32, mut done: impl FnMut(&mut Bench) -> bool) -> u32 {
        for n in 1..=limit {
            self.step();
            if done(self) {
                return n;
            }
        }
        panic!(
            "not done in {limit} ticks: at {:?} speed {} state {:?}",
            self.me().pos,
            self.me().speed,
            self.state()
        );
    }

    fn state(&self) -> &ScoutState {
        self.cached.state()
    }

    /// Holding: at rest, commanding zero speed and zero turn.
    fn holding(&self) -> bool {
        self.me().speed == 0.0 && self.last == MoveCommand::default()
    }

    /// At rest within `ARRIVE` of `p`.
    fn at_rest_on(&self, p: Vec2) -> bool {
        self.me().speed == 0.0 && self.me().pos.dist(p) <= 0.5
    }
}

fn go_to(x: f64, y: f64, keep_away: bool) -> Order {
    Order::Scout(ScoutOrder::GoTo {
        point: Vec2::new(x, y),
        keep_away,
    })
}

const ACTIVE: UnitState = UnitState::Active { protected: false };

/// The grid node at `(x, y)` (both `5 + 10n`).
fn node(x: f64, y: f64) -> Node {
    let at = |v: f64| ((v - 5.0) / 10.0) as u32;
    assert_eq!(
        (f64::from(at(x)) * 10.0 + 5.0, f64::from(at(y)) * 10.0 + 5.0),
        (x, y)
    );
    Node {
        row: at(y),
        column: at(x),
    }
}

/// The scout's figures, which the cases below are written against.
#[test]
fn the_xs_scout_moves_as_the_cases_assume() {
    let b = Bench::new(Vec2::new(300.0, 600.0), 0.0, go_to(300.0, 600.0, false));
    let s = b.spec();
    assert_eq!(s.radius, 3.0);
    assert!(s.turn_rate > 0.0 && s.turn_rate < std::f64::consts::FRAC_PI_2);
    assert!(s.top_speed > 0.0 && s.acceleration > 0.0);
}

// ------------------------------------------------- movement (§7, §12) ---

/// Straight-line braking from top speed: it reaches top speed, never
/// reverses or overshoots, and comes to rest within `ARRIVE` of `D`.
#[test]
fn it_brakes_from_top_speed_to_rest_on_the_destination() {
    let d = Vec2::new(500.0, 840.0);
    let mut b = Bench::new(Vec2::new(250.0, 840.0), 0.0, go_to(d.x, d.y, false));
    let vmax = b.spec().top_speed;
    let mut top = false;
    let mut last = b.me().pos.dist(d);
    b.run(400, |b| {
        top |= b.me().speed == vmax;
        assert!(b.me().speed >= 0.0);
        let now = b.me().pos.dist(d);
        assert!(b.me().pos.x <= d.x + 1e-9, "no overshoot");
        assert!(
            now <= last + 1e-12,
            "{:?} {} {now} {last}",
            b.me().pos,
            b.me().speed
        );
        last = now;
        b.at_rest_on(d)
    });
    assert!(top, "it reached top speed");
    // Arrived: zero speed and zero turn from now on.
    for _ in 0..5 {
        assert_eq!(b.step(), MoveCommand::default());
    }
}

/// A reversal of destination at top speed: it never commands a reverse
/// speed, turns while braking, and arrives at the new destination.
#[test]
fn a_reversed_destination_is_reached_without_reversing() {
    let mut b = Bench::new(Vec2::new(250.0, 840.0), 0.0, go_to(840.0, 840.0, false));
    let vmax = b.spec().top_speed;
    b.run(200, |b| b.me().speed == vmax);
    b.order = go_to(260.0, 840.0, false);
    let c = b.step();
    assert_eq!(c.target_speed, 0.0, "a turn beyond ω first slows to zero");
    assert_eq!(c.turn.abs(), b.spec().turn_rate);
    let d = Vec2::new(260.0, 840.0);
    b.run(600, |b| {
        assert!(b.me().speed >= 0.0);
        b.at_rest_on(d)
    });
}

/// A newly required right-angle turn: the target speed is zero while the
/// turn exceeds ω, then it accelerates along the new heading and arrives.
#[test]
fn a_right_angle_turn_slows_to_turn() {
    let mut b = Bench::new(Vec2::new(250.0, 840.0), 0.0, go_to(840.0, 840.0, false));
    let vmax = b.spec().top_speed;
    let omega = b.spec().turn_rate;
    b.run(200, |b| b.me().speed == vmax);
    let at = b.me().pos;
    let d = Vec2::new(at.x, at.y - 150.0);
    b.order = go_to(d.x, d.y, false);
    let mut turning = 0;
    b.run(600, |b| b.at_rest_on(d));
    // Replay the first calls to check the slowing: a fresh bench.
    let mut b2 = Bench::new(Vec2::new(250.0, 840.0), 0.0, go_to(840.0, 840.0, false));
    b2.run(200, |b| b.me().speed == vmax);
    b2.order = go_to(d.x, d.y, false);
    loop {
        let h = krobots_api::helpers::heading_to(b2.me().pos, d).unwrap();
        let delta = krobots_api::helpers::signed_turn(b2.me().heading, h);
        let c = b2.step();
        if delta.abs() > omega {
            assert_eq!(c.target_speed, 0.0);
            assert_eq!(c.turn, omega.copysign(delta));
            turning += 1;
        } else {
            assert!(c.target_speed > 0.0);
            break;
        }
    }
    assert!(turning >= 4, "a right angle takes several ticks of turning");
}

// ------------------------------------------- the wall cases (§12) ---

/// "A destination 4 m clear of a wall (Crossroads, scout at `(345, 405)`,
/// `D = (356, 405)`, rectangle 2 discovered)": the segment is clear at `r`
/// and at most `2G` long, a direct route, and the scout arrives.
#[test]
fn a_destination_4_m_from_a_wall_is_reached() {
    let d = Vec2::new(356.0, 405.0);
    let mut b = Bench::new(Vec2::new(345.0, 405.0), 0.0, go_to(d.x, d.y, false));
    b.discover(2);
    b.run(100, |b| {
        assert!(!b.stopped, "it never touches the wall");
        b.at_rest_on(d)
    });
}

/// Departure from wall contact: a scout touching rectangle 2 is not clear
/// at `r + C`, so every aim test uses `r`; it leaves and arrives.
#[test]
fn a_scout_in_wall_contact_departs() {
    let d = Vec2::new(300.0, 470.0);
    let mut b = Bench::new(Vec2::new(357.0, 405.0), 0.0, go_to(d.x, d.y, false));
    b.discover(2);
    b.run(400, |b| b.at_rest_on(d));
}

/// A genuinely unreachable destination, inside rectangle 1: the scout
/// goes to the reachable node nearest it and holds there, arrived, with no
/// stall tracker.
#[test]
fn an_unreachable_destination_ends_at_the_nearest_reachable_node() {
    let d = Vec2::new(700.0, 450.0);
    let mut b = Bench::new(Vec2::new(560.0, 450.0), 0.0, go_to(d.x, d.y, false));
    b.discover(1);
    // Rectangle 1 is 620..780 by 380..520. The free nodes nearest D are
    // 85 m from it, at (695, 365), (705, 365), (695, 535) and (705, 535)
    // (y = 375 is 5 m from the wall, short of r + C = 6): the lowest node
    // is (695, 365).
    let t = Vec2::new(695.0, 365.0);
    b.run(400, |b| b.at_rest_on(t));
    let held = b.me().pos;
    for _ in 0..80 {
        assert_eq!(b.step(), MoveCommand::default());
    }
    assert_eq!(b.me().pos, held);
    assert_eq!(b.state().stall, None, "arrival is not tracked");
}

// ----------------------------------------------- keep-away (§4, §12) ---

/// "A threat at `(335, 465)` with the scout at rest at `(494.75, 465)`":
/// 159.75 m, hot, so it escapes to the cold node with the least path cost
/// and holds there.
#[test]
fn a_threat_just_inside_160_m_drives_the_scout_off() {
    let start = Vec2::new(494.75, 465.0);
    let mut b = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    let enemy = Vec2::new(335.0, 465.0);
    // Observed afresh on every tick.
    b.watched = vec![(1, enemy)];
    let c = b.step();
    assert!(c != MoveCommand::default(), "it moves");
    b.run(200, |b| b.holding());
    // It holds on the cold node (495, 465), exactly 160 m from the threat
    // and 0.25 m from where it started.
    assert_eq!(b.me().pos, Vec2::new(495.0, 465.0));
    for _ in 0..10 {
        assert_eq!(b.step(), MoveCommand::default());
    }
}

/// Exactly 160 m is cold: the scout holds on its destination.
#[test]
fn a_threat_at_exactly_160_m_is_cold() {
    let start = Vec2::new(495.0, 465.0);
    let mut b = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    b.watched = vec![(1, Vec2::new(335.0, 465.0))];
    for _ in 0..10 {
        assert_eq!(b.step(), MoveCommand::default());
    }
}

/// Observation ages 19 and 20: a threat counts while `t − s < 20`.
#[test]
fn a_threat_counts_until_age_20() {
    let start = Vec2::new(494.75, 465.0);
    for (age, hot) in [(19, true), (20, false)] {
        let mut b = Bench::new(start, 0.0, go_to(start.x, start.y, true));
        b.enemy(1, Vec2::new(335.0, 465.0), 1000 - age, ACTIVE);
        let c = b.call();
        assert_eq!(c != MoveCommand::default(), hot, "age {age}");
    }
}

/// Reacquisition: with keep-away the scout stops short of a destination
/// near a threat; once the threat ages out it goes on; when the threat is
/// observed again it is driven off again.
#[test]
fn a_reacquired_threat_drives_the_scout_off_again() {
    let enemy = Vec2::new(335.0, 840.0);
    let d = Vec2::new(470.0, 840.0);
    let mut b = Bench::new(
        Vec2::new(700.0, 840.0),
        -std::f64::consts::PI,
        go_to(d.x, d.y, true),
    );
    b.watched = vec![(1, enemy)];
    b.run(500, |b| b.holding());
    // Stopped short of D, on the cold node nearest it.
    // (495, 835) and (495, 845) are 25.5 m from D and cold: the lower row.
    assert!(
        b.me().pos.dist(Vec2::new(495.0, 835.0)) <= 0.5,
        "{:?}",
        b.me().pos
    );
    // The threat is no longer observed: from age 20 it no longer counts.
    b.watched.clear();
    let last_seen = b.t - 1;
    b.run(200, |b| b.at_rest_on(d));
    assert!(b.t > last_seen + 20);
    // Observed again: it escapes, back to a cold node.
    b.watched = vec![(1, enemy)];
    b.run(200, |b| b.holding() && b.me().pos != d);
    assert!(b.me().pos.dist(enemy) >= 160.0);
}

/// Two competing threats (B3): at rest at `(955, 455)` between threats
/// 120 m west and 120 m east, both constrain the escape. The cold nodes
/// with the least path cost are `(955, 345)` and `(955, 565)`, 110 straight
/// north or south; the northern one is the lower node and wins the tie.
/// The contact order does not matter.
#[test]
fn two_threats_drive_the_scout_to_a_cold_node() {
    let start = Vec2::new(955.0, 455.0);
    let (west, east) = (Vec2::new(835.0, 455.0), Vec2::new(1075.0, 455.0));
    for watched in [vec![(1, west), (2, east)], vec![(1, east), (2, west)]] {
        let mut b = Bench::new(start, 0.0, go_to(start.x, start.y, true));
        b.watched = watched;
        b.step();
        let i = b.cached.inspection();
        assert!(i.escape);
        assert_eq!(i.target, Some((node(955.0, 345.0), 110)));
        b.run(400, |b| b.holding() && b.me().pos != start);
        let p = b.me().pos;
        assert!(p.dist(Vec2::new(955.0, 345.0)) <= 0.5, "{p:?}");
        assert!(p.dist(west) >= 160.0 && p.dist(east) >= 160.0, "{p:?}");
    }
}

/// A completely hot reachable component (B3): threats on a 30 m lattice
/// with the one at `(840, 840)` left out make every node hot, and the nodes
/// farthest from their nearest threat are the four round the gap, each
/// 25.5 m from two threats. The lowest of them, `(835, 835)`, is the
/// target, wherever the scout starts; it arrives there and holds (§6
/// *Arrival*: "in escape mode with no cold node in `R`"). Moving one threat
/// by 2 m leaves every node hot, but changes which node is farthest, and the
/// target is reconsidered.
#[test]
fn an_all_hot_component_sends_the_scout_as_far_as_it_can() {
    let start = Vec2::new(755.0, 745.0);
    let gap = Vec2::new(840.0, 840.0);
    let mut b = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    let lattice: Vec<Vec2> = (0..47)
        .flat_map(|i| {
            (0..30).map(move |j| Vec2::new(30.0 + 30.0 * f64::from(i), 30.0 + 30.0 * f64::from(j)))
        })
        .filter(|&p| p != gap)
        .collect();
    b.watched = lattice
        .iter()
        .enumerate()
        .map(|(n, &p)| (n as u32, p))
        .collect();
    b.step();
    let i = b.cached.inspection();
    assert!(i.escape);
    assert_eq!(i.target.map(|t| t.0), Some(node(835.0, 835.0)));
    b.run(600, |b| b.holding() && b.me().pos.dist(gap) < 10.0);
    let held = b.me().pos;
    assert!(held.dist(Vec2::new(835.0, 835.0)) <= 0.5, "{held:?}");
    for _ in 0..10 {
        assert_eq!(b.step(), MoveCommand::default());
    }
    assert_eq!(b.me().pos, held);
    // The threat at (810, 840) moves to (812, 840): (835, 835) and
    // (835, 845) are now 23.5 m from it, and (845, 835) is the lowest of
    // the farthest nodes. Every node is still hot.
    let moved = b
        .watched
        .iter()
        .position(|w| w.1 == Vec2::new(810.0, 840.0))
        .unwrap();
    b.watched[moved].1 = Vec2::new(812.0, 840.0);
    b.step();
    assert_eq!(
        b.cached.inspection().target.map(|t| t.0),
        Some(node(845.0, 835.0))
    );
    b.run(200, |b| {
        b.holding() && b.me().pos.dist(Vec2::new(845.0, 835.0)) <= 0.5
    });
}

/// The same destination with keep-away enabled and disabled: enabled,
/// it stops short of a destination near a threat; disabled, it goes there.
#[test]
fn keep_away_on_and_off_for_one_destination() {
    let enemy = Vec2::new(335.0, 840.0);
    let d = Vec2::new(470.0, 840.0);
    for keep_away in [true, false] {
        let mut b = Bench::new(
            Vec2::new(700.0, 840.0),
            -std::f64::consts::PI,
            go_to(d.x, d.y, keep_away),
        );
        b.watched = vec![(1, enemy)];
        b.run(500, |b| b.holding() && b.t > 1010);
        assert_eq!(b.at_rest_on(d), !keep_away, "keep_away {keep_away}");
        if keep_away {
            assert!(b.me().pos.dist(enemy) >= 160.0);
        }
    }
}

// ------------------------------- friends, stuns and stalls (§8, §12) ---

/// An occupied recall destination: a friend sits on the gate centre, so
/// in travelling mode its footprint is a blocker, and the recalled scout
/// stops beside it without touching it.
#[test]
fn an_occupied_recall_destination() {
    let mut b = Bench::new(
        Vec2::new(300.0, 450.0),
        -std::f64::consts::PI,
        Order::Scout(ScoutOrder::Recall),
    );
    let centre = b.arena.gate.centre();
    b.friend(1, centre);
    b.run(400, |b| {
        assert!(!b.stopped, "it never runs into the friend");
        b.holding() && b.me().pos.dist(centre) < 30.0
    });
    let held = b.me().pos;
    for _ in 0..20 {
        b.step();
    }
    assert_eq!(b.me().pos, held, "it holds beside the friend");
}

/// A stun between calls: the first call after the gap establishes no
/// obstruction, though the reboot left it at zero speed, and a replacement
/// order given during the stun is first acted on at reboot.
#[test]
fn a_stun_between_calls_is_a_gap() {
    let mut b = Bench::new(Vec2::new(250.0, 840.0), 0.0, go_to(840.0, 840.0, false));
    b.run(20, |b| b.me().speed > 0.0);
    let c = b.step();
    assert!(c.target_speed > 0.0);
    // Stunned: halted, not called, for 150 ticks; the coach replaces the
    // order meanwhile.
    b.bodies[0].body.speed = 0.0;
    for _ in 0..150 {
        b.advance(None);
    }
    b.order = go_to(250.0, 840.0, false);
    let blocks = b.state().blocks.len();
    let c = b.step();
    assert_eq!(
        b.state().blocks.len(),
        blocks,
        "no contact block after a gap"
    );
    assert_eq!(c.target_speed, 0.0);
    assert_ne!(c.turn, 0.0, "it turns toward the new destination at once");
}

/// Right of way: a scout stopped by a friend ahead, within reach, yields
/// for ten ticks when the friend has the lower roster position, and adds a
/// contact block otherwise.
#[test]
fn right_of_way_goes_to_the_lower_roster_position() {
    let d = Vec2::new(400.0, 840.0);
    for (friend, yields) in [(1usize, true), (3usize, false)] {
        let mut b = Bench::scout(2, Vec2::new(300.0, 840.0), 0.0, go_to(d.x, d.y, false));
        b.friend(friend, Vec2::new(320.0, 840.0));
        b.run(30, |b| b.stopped);
        let (t, p, h) = (b.t, b.me().pos, b.me().heading);
        let c = b.step();
        let st = b.state();
        if yields {
            assert_eq!(st.yield_end, Some(t + 10), "friend {friend}");
            assert_eq!(st.last_yield_start, Some(t));
            assert!(st.blocks.is_empty());
            assert_eq!(c, MoveCommand::default());
            // It waits out the yield, then plans again and adds a contact
            // block, the yield not being permitted again for 60 ticks.
            for _ in 0..9 {
                assert_eq!(b.step(), MoveCommand::default());
            }
            assert!(b.state().yield_end.is_some());
            b.step();
            assert_eq!(b.state().yield_end, None);
        } else {
            assert_eq!(st.yield_end, None, "friend {friend}");
            assert_eq!(st.blocks.len(), 1, "one contact block");
            let block = st.blocks[0];
            assert_eq!(block.expires, t + 60);
            // "centre + Vec2::from_heading(h) × (r + C + BLOCK_RADIUS)".
            assert_eq!(block.centre, p + Vec2::from_heading(h) * 9.0);
        }
    }
}

/// West of rectangle 2 with the destination east of it: a grid route.
fn behind_the_wall() -> Bench {
    let mut b = Bench::new(Vec2::new(330.0, 300.0), 0.0, go_to(420.0, 300.0, false));
    b.discover(2);
    b
}

/// Plays a pinned scout until its stall tracker has been set for `n`
/// ticks without improvement; returns the low tick.
fn pinned_for(b: &mut Bench, n: u32) -> u32 {
    b.run(50, |b| b.me().speed > 0.0);
    b.pinned = Some(b.me().pos);
    b.step();
    let low = b.state().stall.expect("a grid route is tracked").low_tick;
    while b.t < low + n {
        b.step();
        assert!(b.me().speed > 0.0, "not stopped, only pinned");
    }
    low
}

/// A stall: sixty ticks on a grid route without a lower `cost(S)` add one
/// stall block 9 m ahead toward the aim point, clear the tracker, and plan
/// again; the next eligible call establishes a new low (council ruling 2).
#[test]
fn a_stall_adds_a_block_and_plans_again() {
    let mut b = behind_the_wall();
    let low = pinned_for(&mut b, 60);
    assert_eq!(b.t, low + 60);
    assert!(b.state().blocks.is_empty());
    let centre = b.me().pos;
    // Pinned in place, the plan does not change between calls: the aim of
    // the last call is the aim of the triggering call's first plan.
    let aim = b.cached.inspection().aim.expect("a route");
    let before = b.state().clone();
    let first = b.last;
    let c = b.call();
    let st = b.state().clone();
    assert_eq!(st.stall, None, "a trigger leaves the tracker clear");
    assert_eq!(st.blocks.len(), 1, "one stall block");
    assert_eq!(st.blocks[0].expires, low + 60 + 60);
    // B5: 9 m from the centre toward the aim point.
    let h = heading_to(centre, aim).unwrap();
    assert_eq!(st.blocks[0].centre, centre + Vec2::from_heading(h) * 9.0);
    // The command is the second plan's: a controller holding the block
    // already, on the same view, gives the same command.
    let mut fresh = b.resumed(ScoutState {
        last_call: before.last_call,
        ..st.clone()
    });
    assert_eq!(b.probe(&mut fresh), c);
    assert_ne!(c, first, "the block changed the route");
    b.last = c;
    b.advance(Some(c));
    b.step();
    assert_eq!(b.state().stall.map(|s| s.low_tick), Some(low + 61));
}

/// A stall coinciding with an obstruction: the contact block is the only
/// block added, and the tracker is cleared.
#[test]
fn a_stall_coinciding_with_an_obstruction_adds_one_block() {
    let mut b = behind_the_wall();
    let low = pinned_for(&mut b, 60);
    // Stopped now: the previous call asked for a positive speed.
    b.bodies[0].body.speed = 0.0;
    let (centre, heading) = (b.me().pos, b.me().heading);
    b.step();
    let st = b.state().clone();
    assert_eq!(st.stall, None);
    assert_eq!(st.blocks.len(), 1, "the contact block alone");
    assert_eq!(
        st.blocks[0].centre,
        centre + Vec2::from_heading(heading) * 9.0
    );
    assert_eq!(st.blocks[0].expires, low + 60 + 60);
}

/// `Recall` and `GoTo` the gate centre with keep-away disabled navigate
/// identically, and replacing one with the other resets nothing.
#[test]
fn recall_is_go_to_the_gate_centre_without_keep_away() {
    let start = Vec2::new(420.0, 300.0);
    let mut recall = Bench::new(start, 1.0, Order::Scout(ScoutOrder::Recall));
    recall.discover(2);
    recall.discover(8);
    let centre = recall.arena.gate.centre();
    let mut go = Bench::new(start, 1.0, go_to(centre.x, centre.y, false));
    go.discover(2);
    go.discover(8);
    for n in 0..400 {
        if n == 150 {
            // A replacement mid-journey, each to the other's form.
            recall.order = go_to(centre.x, centre.y, false);
            go.order = Order::Scout(ScoutOrder::Recall);
        }
        assert_eq!(recall.step(), go.step(), "tick {}", recall.t);
        assert_eq!(recall.state(), go.state());
    }
    assert!(recall.at_rest_on(centre));
}

/// A flag-only replacement (§3): the same destination with the other
/// keep-away setting.
#[test]
fn a_flag_only_replacement_while_travelling_or_stalled() {
    // Travelling on a grid route with no threats: navigation is the same,
    // blocks are kept and the tracker restarts under the new setting.
    let mut flip = behind_the_wall();
    let mut keep = behind_the_wall();
    let low = pinned_for(&mut flip, 30);
    pinned_for(&mut keep, 30);
    flip.order = go_to(420.0, 300.0, true);
    let t = flip.t;
    assert_eq!(flip.step(), keep.step());
    let st = flip.state().clone();
    let stall = st.stall.expect("tracked");
    assert!(stall.keep_away);
    assert_eq!(
        stall.low_tick, t,
        "the current call establishes the new low"
    );
    assert_eq!(keep.state().stall.unwrap().low_tick, low);
    // While stalled: the unflipped scout stalls at low + 60, the flipped
    // one not until t + 60.
    while keep.t <= low + 60 {
        keep.step();
        flip.step();
    }
    assert_eq!(keep.state().blocks.len(), 1);
    assert_eq!(flip.state().blocks.len(), 0);
}

/// Flag-only replacements while escaping and while yielding (B4).
#[test]
fn a_flag_only_replacement_while_escaping_or_yielding() {
    // Escaping: the destination is 15 m inside the hot region. With
    // keep-away it escapes; 4 m on its way out, still hot, the flag is
    // switched off, and it travels back to D and rests there while the
    // threat is still observed.
    let enemy = Vec2::new(335.0, 465.0);
    let d = Vec2::new(480.0, 465.0);
    let mut b = Bench::new(d, 0.0, go_to(d.x, d.y, true));
    b.watched = vec![(1, enemy)];
    b.run(100, |b| b.me().pos.dist(d) >= 4.0);
    assert!(b.me().pos.dist(enemy) < 160.0, "still hot");
    assert!(b.cached.inspection().escape, "escaping when replaced");
    b.order = go_to(d.x, d.y, false);
    b.step();
    assert!(!b.cached.inspection().escape);
    b.run(200, |b| b.at_rest_on(d) && b.holding());
    for _ in 0..20 {
        assert_eq!(b.step(), MoveCommand::default());
    }
    assert!(b.at_rest_on(d));

    // Yielding: a flag-only replacement keeps the yield.
    let d = Vec2::new(400.0, 840.0);
    let mut b = Bench::scout(2, Vec2::new(300.0, 840.0), 0.0, go_to(d.x, d.y, false));
    b.friend(1, Vec2::new(320.0, 840.0));
    b.run(30, |b| b.stopped);
    b.step();
    let end = b.state().yield_end.expect("yielding");
    b.order = go_to(d.x, d.y, true);
    assert_eq!(b.step(), MoveCommand::default());
    assert_eq!(b.state().yield_end, Some(end));
}

/// Yield to escape (B4): a yielding scout whose centre becomes hot with
/// keep-away enabled enters escape mode, which cancels the yield
/// (`yield_end` clears) and keeps when it started (`last_yield_start`).
#[test]
fn entering_escape_cancels_a_yield() {
    let d = Vec2::new(400.0, 840.0);
    let mut b = Bench::scout(2, Vec2::new(300.0, 840.0), 0.0, go_to(d.x, d.y, true));
    b.friend(1, Vec2::new(320.0, 840.0));
    b.run(30, |b| b.stopped);
    let started = b.t;
    b.step();
    assert_eq!(b.state().yield_end, Some(started + 10));
    assert_eq!(b.state().last_yield_start, Some(started));
    // A threat 140 m away is observed.
    b.watched = vec![(1, Vec2::new(300.0, 700.0))];
    let c = b.step();
    assert!(b.cached.inspection().escape);
    assert_eq!(b.state().yield_end, None);
    assert_eq!(b.state().last_yield_start, Some(started));
    assert_ne!(c, MoveCommand::default(), "it escapes");
}

/// A flag-only replacement with a temporary block in place (B4): the block
/// is kept, and with no threats navigation is unchanged.
#[test]
fn a_flag_only_replacement_keeps_a_temporary_block() {
    let d = Vec2::new(400.0, 840.0);
    let bench = || {
        let mut b = Bench::scout(2, Vec2::new(300.0, 840.0), 0.0, go_to(d.x, d.y, false));
        b.friend(3, Vec2::new(320.0, 840.0));
        b.run(30, |b| b.stopped);
        b.step();
        assert_eq!(b.state().blocks.len(), 1, "a contact block");
        b
    };
    let (mut flip, mut keep) = (bench(), bench());
    flip.order = go_to(d.x, d.y, true);
    let block = flip.state().blocks.clone();
    for _ in 0..30 {
        assert_eq!(flip.step(), keep.step());
        assert_eq!(flip.state().blocks, keep.state().blocks);
    }
    assert!(
        flip.state().blocks.contains(&block[0]),
        "kept until it expires"
    );
}

/// Stunned enemies as blockers (§4 item 4, B7): a stunned contact on the
/// straight line to `D`, just inside the clearance its size class gives,
/// forces a grid route while its observation is younger than the reboot
/// duration (age 149) and not from age 150. The radius is its size
/// class's: just outside that clearance it never blocks. A disabled
/// contact at the same point blocks nothing; a protected active contact
/// blocks nothing, but with keep-away it is a threat.
#[test]
fn a_stunned_enemy_blocks_until_the_reboot_duration() {
    let start = Vec2::new(300.0, 840.0);
    let d = Vec2::new(500.0, 840.0);
    let probe = Bench::new(start, 0.0, go_to(d.x, d.y, false));
    let cat = &probe.mechanics.catalogue;
    let radius = |size| match size {
        SizeClass::XS => cat.scout.radius,
        SizeClass::S => cat.chassis(Chassis::S).radius,
        SizeClass::M => cat.chassis(Chassis::M).radius,
        SizeClass::L => cat.chassis(Chassis::L).radius,
    };
    let reboot = probe.mechanics.params.reboot_ticks;
    assert_eq!(reboot, 150);
    let r = probe.spec().radius;
    let grid = |size, offset: f64, age: u32, state: UnitState| {
        let mut b = Bench::new(start, 0.0, go_to(d.x, d.y, false));
        let t = b.t;
        b.contact(1, Vec2::new(400.0, 840.0 + offset), t - age, state, size);
        b.call();
        b.cached.inspection().target.is_some()
    };
    for size in [SizeClass::XS, SizeClass::S, SizeClass::M, SizeClass::L] {
        let rho = r + 3.0 + radius(size);
        let inside = rho - 0.5;
        assert!(grid(size, inside, 149, UnitState::Stunned), "{size:?} 149");
        assert!(!grid(size, inside, 150, UnitState::Stunned), "{size:?} 150");
        assert!(
            !grid(size, rho + 0.5, 149, UnitState::Stunned),
            "{size:?} radius"
        );
        assert!(
            !grid(size, inside, 149, UnitState::Disabled),
            "{size:?} disabled"
        );
        let protected = UnitState::Active { protected: true };
        assert!(!grid(size, inside, 0, protected), "{size:?} protected");
    }
    // The XS radius is the scout's, smaller than any chassis'.
    assert!(radius(SizeClass::XS) < radius(SizeClass::S));
    // A protected active contact is a threat with keep-away enabled.
    let mut b = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    let t = b.t;
    b.contact(
        1,
        Vec2::new(400.0, 840.0),
        t,
        UnitState::Active { protected: true },
        SizeClass::S,
    );
    assert_ne!(b.call(), MoveCommand::default());
    assert!(b.cached.inspection().escape);
}

/// Deployment on a previously observed closed friendly pad, with later
/// pads still closed (§4 items 2 and 3): the team picture records every
/// pad of its own roster closed and never open, its own included. Its own
/// roster's pads are never blockers by observation, and the later ones
/// block by the schedule alone; it leaves its pad and arrives.
#[test]
fn a_scout_deploys_off_a_pad_recorded_closed_among_closed_pads() {
    let d = Vec2::new(300.0, 470.0);
    for k in 0..6 {
        let probe = Bench::new(Vec2::new(0.0, 0.0), 0.0, go_to(d.x, d.y, false));
        let (pad, t) = (probe.roster[k].pad, probe.roster[k].deploys_on);
        let mut b = Bench::at(t, k, pad, 0.0, go_to(d.x, d.y, false));
        let radius = b.mechanics.params.launch_pad_radius;
        b.picture.pads = b
            .roster
            .iter()
            .map(|e| KnownPad {
                disc: Circle {
                    centre: e.pad,
                    radius,
                },
                seen_closed: t.saturating_sub(1),
                seen_open: None,
            })
            .collect();
        assert!(b.roster.iter().any(|e| e.deploys_on > t), "later pads");
        b.run(400, |b| {
            assert!(!b.stopped, "scout {k} never touches a closed pad");
            b.at_rest_on(d)
        });
    }
}

// ------------------------- scout-2: extra-small contacts (§4, §10, §12) ---

/// Plays one tick on two benches that differ only in their contacts and
/// requires the same command, plan and declared state.
fn same_tick(a: &mut Bench, b: &mut Bench, what: &str) -> MoveCommand {
    let (ca, cb) = (a.step(), b.step());
    assert_eq!(ca, cb, "{what}: command, tick {}", a.t - 1);
    assert_eq!(
        a.cached.inspection(),
        b.cached.inspection(),
        "{what}: plan, tick {}",
        a.t - 1
    );
    assert_eq!(a.state(), b.state(), "{what}: declared state");
    assert_eq!(a.me().pos, b.me().pos, "{what}: position");
    ca
}

/// "Active XS 100 m away: Same command, plan and declared state as with
/// that contact absent, for an otherwise identical unobstructed call."
/// The scout travels with keep-away on, an enemy scout 100 m abeam,
/// observed afresh on every tick.
///
/// Catches: an active XS contact counted as a threat (`scout-1`), which
/// sends the scout into escape mode on the first call.
#[test]
fn an_active_xs_100_m_away_changes_nothing() {
    let d = Vec2::new(500.0, 840.0);
    let start = Vec2::new(300.0, 840.0);
    let mut with = Bench::new(start, 0.0, go_to(d.x, d.y, true));
    let mut without = Bench::new(start, 0.0, go_to(d.x, d.y, true));
    with.watched_xs = vec![(1, Vec2::new(300.0, 940.0))];
    let c = same_tick(&mut with, &mut without, "first call");
    assert_ne!(c, MoveCommand::default(), "it sets off");
    assert!(!with.cached.inspection().escape);
    for _ in 0..150 {
        same_tick(&mut with, &mut without, "travelling");
    }
    assert!(with.at_rest_on(d), "{:?}", with.me().pos);
}

/// "Active S at the same position: Escape mode with keep-away enabled.
/// Repeat with a protected S and protected XS." An S, M or L contact,
/// protected or not, 100 m away is a threat (the M and L rows from Astra's
/// sprint 009 review, A1); a protected XS is not, and changes nothing.
///
/// Catches: a predicate that drops every contact, or every protected one
/// (the S cases), one that keeps only S contacts (the M and L cases), and
/// one that excludes only unprotected XS contacts (the protected XS case).
#[test]
fn an_s_at_the_same_position_drives_the_scout_off_and_a_protected_xs_does_not() {
    let d = Vec2::new(500.0, 840.0);
    let start = Vec2::new(300.0, 840.0);
    let enemy = Vec2::new(300.0, 940.0);
    for (size, protected, escape) in [
        (SizeClass::S, false, true),
        (SizeClass::S, true, true),
        (SizeClass::M, false, true),
        (SizeClass::M, true, true),
        (SizeClass::L, false, true),
        (SizeClass::L, true, true),
        (SizeClass::XS, true, false),
    ] {
        let what = format!("{size:?} protected {protected}");
        let mut b = Bench::new(start, 0.0, go_to(d.x, d.y, true));
        let mut none = Bench::new(start, 0.0, go_to(d.x, d.y, true));
        let t = b.t;
        b.contact(1, enemy, t, UnitState::Active { protected }, size);
        let c = b.step();
        assert_eq!(b.cached.inspection().escape, escape, "{what}");
        let plain = none.step();
        if escape {
            assert_ne!(c, plain, "{what}: it escapes");
        } else {
            assert_eq!(c, plain, "{what}");
            assert_eq!(b.cached.inspection(), none.cached.inspection(), "{what}");
            assert_eq!(b.state(), none.state(), "{what}");
        }
    }
}

/// "XS alongside an S threat: Same navigation result as with the S alone,
/// including the chosen escape node." The S at `(335, 465)` drives the
/// scout at `(494.75, 465)` to the cold node `(495, 465)`; an enemy scout
/// 65 m east of it, which would make that node hot, changes nothing.
///
/// Catches: the XS counted as a threat, which moves the escape node.
#[test]
fn an_xs_alongside_an_s_threat_leaves_the_escape_node() {
    let start = Vec2::new(494.75, 465.0);
    let mut both = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    let mut alone = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    for b in [&mut both, &mut alone] {
        b.watched = vec![(1, Vec2::new(335.0, 465.0))];
    }
    both.watched_xs = vec![(2, Vec2::new(560.0, 465.0))];
    same_tick(&mut both, &mut alone, "first call");
    let i = both.cached.inspection();
    assert!(i.escape);
    assert_eq!(i.target.map(|t| t.0), Some(node(495.0, 465.0)));
    for _ in 0..60 {
        same_tick(&mut both, &mut alone, "escaping");
    }
    assert_eq!(both.me().pos, Vec2::new(495.0, 465.0));
    assert!(both.holding());
}

/// "Herding: An active enemy XS follows inside 160 m for several calls
/// without physical contact. The scout continues toward its cold
/// destination." An enemy scout keeps 72 m behind and to one side of the
/// travelling scout on every call, and the scout arrives regardless.
///
/// Catches: the XS counted as a threat, under which the follower herds the
/// scout away from its destination.
#[test]
fn an_enemy_scout_cannot_herd_the_scout() {
    let d = Vec2::new(500.0, 840.0);
    let mut b = Bench::new(Vec2::new(250.0, 840.0), 0.0, go_to(d.x, d.y, true));
    let mut followed = 0;
    for _ in 0..300 {
        let shadow = b.me().pos + Vec2::new(-60.0, 40.0);
        assert!(b.me().pos.dist(shadow) < 160.0);
        b.watched_xs = vec![(1, shadow)];
        b.step();
        assert!(!b.cached.inspection().escape, "tick {}", b.t - 1);
        assert!(!b.stopped, "no physical contact");
        followed += 1;
        if b.at_rest_on(d) {
            break;
        }
    }
    assert!(b.at_rest_on(d), "{:?}", b.me().pos);
    assert!(followed > 50, "followed for many calls");
}

/// "Stunned XS: Ordinary XS blocker radius and expiry still apply. A
/// subsequent active observation removes that blocker without creating a
/// threat." With keep-away on, a stunned enemy scout on the straight line
/// to `D`, just inside the XS clearance, forces a grid route at age 149
/// and not at 150, and not just outside that clearance. The same contact
/// then observed active is neither a blocker nor a threat: the route is
/// direct again.
///
/// Catches: XS contacts dropped from the picture's use altogether (no
/// blocker), a chassis radius used for XS, a stunned XS kept as a blocker
/// after an active observation, and the XS counted as a threat once active.
#[test]
fn a_stunned_xs_still_blocks_and_an_active_one_neither_blocks_nor_threatens() {
    let start = Vec2::new(300.0, 840.0);
    let d = Vec2::new(500.0, 840.0);
    let probe = Bench::new(start, 0.0, go_to(d.x, d.y, true));
    let rho = probe.spec().radius + 3.0 + probe.mechanics.catalogue.scout.radius;
    let grid = |offset: f64, age: u32| {
        let mut b = Bench::new(start, 0.0, go_to(d.x, d.y, true));
        let t = b.t;
        let at = Vec2::new(400.0, 840.0 + offset);
        b.contact(1, at, t - age, UnitState::Stunned, SizeClass::XS);
        b.step();
        let blocked = b.cached.inspection().target.is_some();
        // Observed again on the next call, active: no blocker and no
        // threat.
        let t = b.t;
        b.contact(1, at, t, ACTIVE, SizeClass::XS);
        b.call();
        let i = b.cached.inspection();
        assert!(!i.escape, "active XS is no threat");
        assert_eq!(i.target, None, "a direct route again");
        blocked
    };
    let inside = rho - 0.5;
    assert!(grid(inside, 149), "age 149 blocks");
    assert!(!grid(inside, 150), "age 150 does not");
    assert!(!grid(rho + 0.5, 149), "the XS radius");
    // The S radius would have blocked here.
    let s = probe.mechanics.catalogue.chassis(Chassis::S).radius;
    assert!(rho + 0.5 < probe.spec().radius + 3.0 + s);
}

/// "All-hot component: Adding or removing active XS contacts cannot change
/// the maximum-separation node selected against genuine threats." The
/// lattice of S threats of the all-hot case selects `(835, 835)`; enemy
/// scouts at the gap and beside it, then removed again, change nothing.
///
/// Catches: XS contacts counted as threats, which fill the gap and move the
/// farthest node.
#[test]
fn xs_contacts_do_not_move_the_all_hot_target() {
    let start = Vec2::new(755.0, 745.0);
    let gap = Vec2::new(840.0, 840.0);
    let lattice: Vec<(u32, Vec2)> = (0..47)
        .flat_map(|i| {
            (0..30).map(move |j| Vec2::new(30.0 + 30.0 * f64::from(i), 30.0 + 30.0 * f64::from(j)))
        })
        .filter(|&p| p != gap)
        .enumerate()
        .map(|(n, p)| (n as u32, p))
        .collect();
    let mut with = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    let mut without = Bench::new(start, 0.0, go_to(start.x, start.y, true));
    with.watched = lattice.clone();
    without.watched = lattice;
    let scouts = vec![
        (5000, gap),
        (5001, Vec2::new(835.0, 835.0)),
        (5002, Vec2::new(845.0, 845.0)),
    ];
    for phase in 0..3 {
        // Added, then removed: they stop being observed and their last
        // observations are dropped from the picture.
        if phase == 1 {
            with.watched_xs = scouts.clone();
        } else if phase == 2 {
            with.watched_xs.clear();
            with.picture.contacts.retain(|c| c.contact.0 < 5000);
        }
        for _ in 0..40 {
            same_tick(&mut with, &mut without, &format!("phase {phase}"));
            let i = with.cached.inspection();
            assert!(i.escape);
            assert_eq!(i.target.map(|t| t.0), Some(node(835.0, 835.0)));
        }
    }
}

/// "Yield: A nearby active enemy XS does not cancel an existing friendly
/// yield. A qualifying non-XS threat that makes the centre hot does."
///
/// Catches: the XS counted as a threat (which cancels the yield and
/// escapes), and a yield that ignores threats altogether (the S half).
#[test]
fn an_enemy_scout_does_not_cancel_a_yield_and_a_threat_does() {
    let d = Vec2::new(400.0, 840.0);
    let mut b = Bench::scout(2, Vec2::new(300.0, 840.0), 0.0, go_to(d.x, d.y, true));
    b.friend(1, Vec2::new(320.0, 840.0));
    b.run(30, |b| b.stopped);
    let started = b.t;
    b.step();
    assert_eq!(b.state().yield_end, Some(started + 10));
    // An enemy scout 140 m away: the yield goes on.
    let near = Vec2::new(300.0, 700.0);
    b.watched_xs = vec![(1, near)];
    for _ in 0..5 {
        assert_eq!(b.step(), MoveCommand::default());
        assert!(!b.cached.inspection().escape);
        assert_eq!(b.state().yield_end, Some(started + 10));
    }
    // An S at the same point makes the centre hot: escape cancels it.
    b.watched = vec![(2, near)];
    let c = b.step();
    assert!(b.cached.inspection().escape);
    assert_eq!(b.state().yield_end, None);
    assert_eq!(b.state().last_yield_start, Some(started));
    assert_ne!(c, MoveCommand::default(), "it escapes");
}

/// "Cached and uncached execution: Identical commands and declarations
/// through appearances, ageing, stun and reacquisition of XS contacts."
/// Every call on the bench compares the cached controller with the
/// uncached reference. Here the scout holds, arrived, on the reachable node
/// `(695, 365)` nearest a destination inside rectangle 1, planning a grid
/// route on every call, so the caches are in use throughout. An enemy
/// scout appears 60 m away and ages out (no threat either way); then one
/// is observed stunned 8.5 m from the held node, which leaves that node
/// short of `r + C` and moves the target to `(705, 365)`; then it is
/// reacquired active there, the blocker goes, and the scout returns.
///
/// Catches: a cache keyed on blocker words that leave XS contacts out
/// (mutation-tested), which keeps the stale layer when the stunned XS
/// appears: the reference moves, the cache holds.
#[test]
fn cached_and_uncached_agree_through_xs_contacts_coming_and_going() {
    let d = Vec2::new(700.0, 450.0);
    let mut b = Bench::new(Vec2::new(560.0, 450.0), 0.0, go_to(d.x, d.y, true));
    b.discover(1);
    let held = Vec2::new(695.0, 365.0);
    b.run(400, |b| b.at_rest_on(held) && b.holding());
    assert_eq!(
        b.cached.inspection().target.map(|t| t.0),
        Some(node(695.0, 365.0)),
        "a grid route, arrived"
    );
    // Appearance, refreshed for ten calls: nothing changes.
    b.watched_xs = vec![(1, held + Vec2::new(-60.0, 0.0))];
    for _ in 0..10 {
        assert_eq!(b.step(), MoveCommand::default());
    }
    // Ageing: no longer observed, past age 20.
    b.watched_xs.clear();
    for _ in 0..25 {
        assert_eq!(b.step(), MoveCommand::default());
    }
    // Stunned 8.5 m from the held node: it is no longer free.
    let stunned = Vec2::new(689.0, 359.0);
    let t = b.t;
    b.contact(1, stunned, t, UnitState::Stunned, SizeClass::XS);
    b.step();
    assert_eq!(
        b.cached.inspection().target.map(|t| t.0),
        Some(node(705.0, 365.0))
    );
    let next = Vec2::new(705.0, 365.0);
    b.run(200, |b| b.at_rest_on(next) && b.holding());
    // Reacquired active where it lay: no blocker, no threat.
    b.watched_xs = vec![(1, stunned)];
    b.run(200, |b| {
        assert!(!b.cached.inspection().escape);
        b.at_rest_on(held) && b.holding()
    });
}
