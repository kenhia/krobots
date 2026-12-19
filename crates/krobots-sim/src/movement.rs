//! Movement, collision and energy (ref-6 §5, ruleset v7 §10.2).
//!
//! Each tick every unit that can move gets a command: a target speed and a
//! turn. [`resolve_movement`] applies ref-6 §5's five steps to all of them
//! together:
//!
//! 1. clamp the target speed to `[−vmax ÷ 2, vmax]` and the turn to the
//!    turn rate;
//! 2. turn, then move the speed toward the target by at most `vmax ÷ 15`;
//! 3. if the unit cannot pay for that speed, cut it to what it can pay for,
//!    keeping the sign (this overrides the braking limit);
//! 4. sweep every unit along its new heading at once, stopping each one at
//!    its first contact with the field edge, an obstacle, a closed launch
//!    pad or a blocking unit, and charge for the distance actually
//!    travelled;
//! 5. the velocity after this is the one beam accuracy uses.
//!
//! Collisions are resolved without team or array order (ref-6 §5
//! [council], ruling O1): the engine finds the earliest contacts at which
//! continued relative motion would cause overlap, stops each unit whose
//! own velocity points toward the other side of any of them, applies those
//! stops together, and continues. A unit moving away or along keeps going;
//! no unit pushes another. Each round stops at least one unit, so a tick
//! takes at most one round per unit plus one.

use crate::geom::{Circle, ConvexPolygon, Shape, Vec2};
use crate::unit::UnitSpec;
use std::f64::consts::{PI, TAU};

/// How close counts as touching, metres. A numerical convention of this
/// build, not a rule: positions that should be exactly in contact can end a
/// few ulps apart, and a unit that close is treated as touching (so it may
/// move away or along, and is stopped if it moves in).
pub const CONTACT_EPSILON: f64 = 1e-9;

/// A touching unit whose motion toward the surface it touches is no more
/// than this, metres per tick, is moving along it, not into it. A numerical
/// convention: a heading's direction vector is rounded (`cos π/2` is 6e-17,
/// not 0), so a unit driving exactly along a wall would otherwise be stopped
/// by rounding. The most a unit can sink into a surface this way is this
/// figure per tick, 6e-9 m over a 6000-tick segment.
pub const TANGENT_EPSILON: f64 = 1e-12;

/// Contacts whose times differ by no more than this fraction of a tick are
/// "simultaneous" and resolved together. A numerical convention: two
/// contacts that are simultaneous in exact arithmetic can be computed a few
/// ulps apart.
pub const TIME_EPSILON: f64 = 1e-12;

/// A movement command (ref-6 §5, §6 "one movement command").
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct MoveCommand {
    /// Target speed, m/tick; negative for reverse.
    pub target_speed: f64,
    /// Turn this tick, radians; positive is anticlockwise on screen.
    pub turn: f64,
}

/// The movement figures of one unit (from [`UnitSpec`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mobility {
    /// Top speed `vmax`.
    pub top_speed: f64,
    /// Acceleration and braking per tick.
    pub acceleration: f64,
    /// Fastest reverse, positive.
    pub reverse_speed: f64,
    /// Turn rate, rad/tick.
    pub turn_rate: f64,
    /// Energy per metre travelled.
    pub energy_per_metre: f64,
}

impl Mobility {
    /// A unit's mobility.
    pub fn of(spec: &UnitSpec) -> Self {
        Self {
            top_speed: spec.top_speed,
            acceleration: spec.acceleration,
            reverse_speed: spec.reverse_speed,
            turn_rate: spec.turn_rate,
            energy_per_metre: spec.energy_per_metre,
        }
    }
}

/// One unit on the field as movement sees it: active (protected or not) or
/// stunned. Disabled units and units still waiting to deploy are not
/// bodies; a waiting unit's closed launch pad is an obstacle instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// Centre.
    pub pos: Vec2,
    /// Heading, radians, kept in `[−π, π)`.
    pub heading: f64,
    /// Current speed, m/tick (negative in reverse).
    pub speed: f64,
    /// Energy in store.
    pub energy: f64,
    /// Footprint radius.
    pub radius: f64,
    /// Movement figures.
    pub mobility: Mobility,
    /// Velocity after the last movement step (ref-6 §5 step 5).
    pub velocity: Vec2,
}

/// Everything a body can hit that is not another body.
#[derive(Clone, Debug, Default)]
pub struct Surroundings<'a> {
    /// Field width.
    pub width: f64,
    /// Field height.
    pub height: f64,
    /// Static obstacles.
    pub obstacles: Vec<&'a Shape>,
    /// Closed launch pads (ref-6 §2.1: they block movement like obstacles).
    pub closed_pads: Vec<Circle>,
}

impl<'a> Surroundings<'a> {
    /// A field's edge and static obstacles, plus the launch pads still
    /// closed this tick.
    pub fn of(field: &'a crate::field::Field, closed_pads: Vec<Circle>) -> Self {
        Self {
            width: field.width,
            height: field.height,
            obstacles: field.obstacles.iter().map(|o| &o.shape).collect(),
            closed_pads,
        }
    }
}

/// What stopped a body this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The field edge.
    Edge,
    /// A static obstacle, by its index in [`Surroundings::obstacles`].
    Obstacle(usize),
    /// A closed launch pad, by its index in [`Surroundings::closed_pads`].
    Pad(usize),
    /// Another body, by its index.
    Body(usize),
}

/// What happened to one body in a movement step.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveOutcome {
    /// Metres travelled.
    pub distance: f64,
    /// Energy charged.
    pub energy_spent: f64,
    /// Every simultaneous contact that stopped it, in canonical order (edge,
    /// obstacles, pads, bodies, each by index); empty if nothing did. Body
    /// indices are positions in the slice passed in, so a caller holding
    /// bodies in another order remaps them and gets the same set. This is
    /// engine information: what a controller may learn of it is for the
    /// observation rules.
    pub stopped_by: Vec<Stop>,
    /// The command was not finite and was replaced by zero speed and zero
    /// turn (see [`MoveCommand::sanitized`]).
    pub command_fault: bool,
}

impl MoveOutcome {
    /// Whether a contact stopped the body.
    pub fn stopped(&self) -> bool {
        !self.stopped_by.is_empty()
    }
}

impl MoveCommand {
    /// The command if both figures are finite; otherwise zero target speed
    /// and zero turn, and `true` for a controller fault. An engine safety
    /// convention, not a rule (checkpoint 2 review M6): one controller's
    /// bad arithmetic must not put a NaN into the shared simulation.
    pub fn sanitized(self) -> (Self, bool) {
        if self.target_speed.is_finite() && self.turn.is_finite() {
            (self, false)
        } else {
            (Self::default(), true)
        }
    }
}

/// Wraps a heading into `[−π, π)`.
pub fn wrap_heading(h: f64) -> f64 {
    (h + PI).rem_euclid(TAU) - PI
}

/// Recharges energy for one tick, never above capacity (ref-6 §4.3).
pub fn recharge(energy: f64, capacity: f64, rate: f64) -> f64 {
    (energy + rate).min(capacity)
}

/// Steps 1 to 3 for one body: the heading and speed it will sweep with.
/// The command must be finite (see [`MoveCommand::sanitized`]).
pub fn plan(body: &Body, cmd: MoveCommand) -> (f64, f64) {
    let m = &body.mobility;
    // Step 1: clamp.
    let target = cmd.target_speed.clamp(-m.reverse_speed, m.top_speed);
    let turn = cmd.turn.clamp(-m.turn_rate, m.turn_rate);
    // Step 2: turn, then accelerate or brake by at most the acceleration.
    let heading = wrap_heading(body.heading + turn);
    let delta = (target - body.speed).clamp(-m.acceleration, m.acceleration);
    let mut speed = body.speed + delta;
    // Step 3: what the unit can pay for this tick overrides braking.
    if m.energy_per_metre > 0.0 {
        let affordable = body.energy / m.energy_per_metre;
        if speed.abs() > affordable {
            speed = affordable.copysign(speed);
        }
    }
    (heading, speed)
}

/// One contact found in a round: when (absolute tick fraction) and who.
#[derive(Clone, Copy)]
struct Contact {
    /// Absolute time within the tick.
    at: f64,
    /// The moving body, or the first body of a pair.
    i: usize,
    /// What it meets.
    what: Stop,
    /// For a body pair, each unit's own approach along `n`: `i`'s velocity
    /// toward `j`, and `j`'s toward `i`. Unused for fixed geometry.
    approach: (f64, f64),
    /// Relative speed, metres per tick: turns a time past the end of the
    /// tick into a distance (N2).
    rate: f64,
}

impl Contact {
    fn fixed(at: f64, i: usize, what: Stop, rate: f64) -> Self {
        Self {
            at,
            i,
            what,
            approach: (0.0, 0.0),
            rate,
        }
    }
}

/// A contact between two moving discs (see [`pair_contact`]).
#[derive(Clone, Copy, Debug)]
struct PairHit {
    /// Time, tick fractions from now.
    at: f64,
    /// Unit vector from `i` toward `j` at contact.
    n: Vec2,
    /// `i`'s own velocity component toward `j`.
    approach_i: f64,
    /// `j`'s own velocity component toward `i`.
    approach_j: f64,
}

/// Resolves one movement step for every body together (ref-6 §5).
/// `commands[i]` is body `i`'s command; `None` means the body does not move
/// this tick (a stunned unit), though it still blocks. Returns one outcome
/// per body.
///
/// Rounds: find the earliest contacts at which continued relative motion
/// would cause overlap; for each, using the velocities before any is
/// resolved, stop every unit whose own velocity points toward the other
/// side; apply all those stops together; repeat from that instant. Every
/// accepted contact stops at least one moving unit (see
/// [`TANGENT_EPSILON`]), so there are at most as many rounds as units, plus
/// one. Positions are always `start + displacement × elapsed`, from the
/// tick's start, so subdividing the tick adds no rounding.
pub fn resolve_movement(
    env: &Surroundings,
    bodies: &mut [Body],
    commands: &[Option<MoveCommand>],
) -> Vec<MoveOutcome> {
    assert_eq!(bodies.len(), commands.len(), "one command slot per body");
    let n = bodies.len();
    let mut disp = vec![Vec2::default(); n];
    let mut moving = vec![false; n];
    let mut fault = vec![false; n];
    for i in 0..n {
        if let Some(cmd) = commands[i] {
            let (cmd, bad) = cmd.sanitized();
            fault[i] = bad;
            let (heading, speed) = plan(&bodies[i], cmd);
            bodies[i].heading = heading;
            bodies[i].speed = speed;
            disp[i] = Vec2::from_heading(heading) * speed;
            moving[i] = speed != 0.0;
        } else {
            bodies[i].speed = 0.0;
        }
    }
    let start: Vec<Vec2> = bodies.iter().map(|b| b.pos).collect();
    let mut stopped_by: Vec<Vec<Stop>> = vec![Vec::new(); n];
    // When each body stopped; 1.0 for one that moved the whole tick.
    let mut moved_for = vec![1.0f64; n];
    let mut now = 0.0f64;

    // Contacts with stationary geometry, from each body's whole trajectory
    // in absolute tick time (N2): they do not change while the body moves,
    // and computing them from a rounded mid-tick position would turn a
    // fixed position error into a time error that grows as speed falls.
    let mut fixed: Vec<Vec<Contact>> = vec![Vec::new(); n];
    for i in (0..n).filter(|&i| moving[i]) {
        let (p, d, r) = (start[i], disp[i], bodies[i].radius);
        let rate = d.len();
        let mut add = |hit: Option<(f64, Vec2)>, what: Stop| {
            if let Some((at, _)) = hit {
                fixed[i].push(Contact::fixed(at, i, what, rate));
            }
        };
        add(edge_contact(env, p, d, r), Stop::Edge);
        for (k, shape) in env.obstacles.iter().enumerate() {
            add(shape_contact(shape, p, d, r), Stop::Obstacle(k));
        }
        for (k, pad) in env.closed_pads.iter().enumerate() {
            let hit = pair_contact(p, d, pad.centre, Vec2::default(), r + pad.radius);
            add(hit.map(|h| (h.at, h.n)), Stop::Pad(k));
        }
    }

    while moving.iter().any(|&m| m) {
        let moving_before = moving.iter().filter(|&&m| m).count();
        let d = |i: usize| if moving[i] { disp[i] } else { Vec2::default() };
        let mut contacts: Vec<Contact> = Vec::new();
        for i in (0..n).filter(|&i| moving[i]) {
            contacts.extend(fixed[i].iter().copied());
        }
        for i in 0..n {
            for j in i + 1..n {
                let r = bodies[i].radius + bodies[j].radius;
                // Both moving: their relative motion is unchanged since the
                // start of the tick, so use it in absolute time too. One
                // stopped: from where the mover is now.
                let (hit, base) = match (moving[i], moving[j]) {
                    (false, false) => continue,
                    (true, true) => (pair_contact(start[i], d(i), start[j], d(j), r), 0.0),
                    _ => {
                        let at = |k: usize| {
                            if moving[k] {
                                start[k] + disp[k] * now
                            } else {
                                bodies[k].pos
                            }
                        };
                        (pair_contact(at(i), d(i), at(j), d(j), r), now)
                    }
                };
                if let Some(h) = hit {
                    contacts.push(Contact {
                        at: base + h.at,
                        i,
                        what: Stop::Body(j),
                        approach: (h.approach_i, h.approach_j),
                        rate: (d(j) - d(i)).len(),
                    });
                }
            }
        }
        // A contact due at the very end of the tick still counts (M2): by
        // time, or by distance for a slow unit whose time rounds past the
        // end (N2).
        contacts.retain(|c| c.at <= 1.0 + TIME_EPSILON || (c.at - 1.0) * c.rate <= CONTACT_EPSILON);
        let Some(first) = contacts.iter().map(|c| c.at).reduce(f64::min) else {
            break;
        };
        // Required stops, from the velocities before any is resolved. A body
        // contact was accepted because the two approaches sum to more than
        // TANGENT_EPSILON, so at least one exceeds half of it (N1): the
        // same numbers decide both.
        let mut stops: Vec<(usize, Stop)> = Vec::new();
        for c in contacts.iter().filter(|c| c.at <= first + TIME_EPSILON) {
            match c.what {
                Stop::Body(j) => {
                    if c.approach.0 > TANGENT_EPSILON / 2.0 {
                        stops.push((c.i, Stop::Body(j)));
                    }
                    if c.approach.1 > TANGENT_EPSILON / 2.0 {
                        stops.push((j, Stop::Body(c.i)));
                    }
                }
                other => stops.push((c.i, other)),
            }
        }
        let at = first.min(1.0);
        for (i, s) in stops {
            if moving[i] {
                moving[i] = false;
                moved_for[i] = at;
                bodies[i].pos = start[i] + disp[i] * at;
                bodies[i].speed = 0.0;
            }
            stopped_by[i].push(s);
        }
        now = at;
        let moving_after = moving.iter().filter(|&&m| m).count();
        assert!(
            moving_after < moving_before,
            "a movement round must stop at least one unit"
        );
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        if moving[i] {
            bodies[i].pos = start[i] + disp[i];
        }
        let distance = disp[i].len() * moved_for[i];
        let b = &mut bodies[i];
        let spent = b.mobility.energy_per_metre * distance;
        b.energy = (b.energy - spent).max(0.0);
        // A unit standing still has positive-zero speed and velocity: a
        // product of the heading and a zero speed keeps the signs of the
        // heading's components, which would tell an observer where a
        // stationary enemy faces (korg:5558 A1). `-0.0 == 0.0`, so this
        // also catches a negative zero from the energy cut-off.
        if b.speed == 0.0 {
            b.speed = 0.0;
            b.velocity = Vec2::default();
        } else {
            b.velocity = Vec2::from_heading(b.heading) * b.speed;
        }
        let mut s = std::mem::take(&mut stopped_by[i]);
        s.sort_by_key(|&x| stop_rank(x));
        s.dedup();
        out.push(MoveOutcome {
            distance,
            energy_spent: spent,
            stopped_by: s,
            command_fault: fault[i],
        });
    }
    out
}

fn stop_rank(s: Stop) -> (u8, usize) {
    match s {
        Stop::Edge => (0, 0),
        Stop::Obstacle(k) => (1, k),
        Stop::Pad(k) => (2, k),
        Stop::Body(k) => (3, k),
    }
}

/// Earliest time (tick fractions from now) at which a disc at `p`, radius
/// `r`, moving by `d` per tick, meets the field edge while moving out of
/// the field faster than [`TANGENT_EPSILON`], with the outward normal.
fn edge_contact(env: &Surroundings, p: Vec2, d: Vec2, r: f64) -> Option<(f64, Vec2)> {
    let mut best: Option<(f64, Vec2)> = None;
    let mut consider = |pos: f64, vel: f64, lo: f64, hi: f64, axis: Vec2| {
        let hit = if vel > TANGENT_EPSILON {
            let t = if pos >= hi - CONTACT_EPSILON {
                0.0
            } else {
                (hi - pos) / vel
            };
            Some((t, axis))
        } else if vel < -TANGENT_EPSILON {
            let t = if pos <= lo + CONTACT_EPSILON {
                0.0
            } else {
                (lo - pos) / vel
            };
            Some((t, -axis))
        } else {
            None
        };
        if let Some(h) = hit {
            if best.is_none_or(|b| h.0 < b.0) {
                best = Some(h);
            }
        }
    };
    consider(p.x, d.x, r, env.width - r, Vec2::new(1.0, 0.0));
    consider(p.y, d.y, r, env.height - r, Vec2::new(0.0, 1.0));
    best
}

/// Earliest contact of two discs moving linearly: centres `pi`, `pj`,
/// displacements `di`, `dj` per tick, touching distance `r`. Returns the
/// time (tick fractions from now) and the unit vector from `i` toward `j`
/// at that moment. A contact counts only where continued relative motion
/// would cause overlap: the closing speed along that vector must exceed
/// [`TANGENT_EPSILON`]. So touching discs moving apart or along each other,
/// and discs whose paths only graze (closest approach exactly `r`), are
/// not contacts (review M1).
fn pair_contact(pi: Vec2, di: Vec2, pj: Vec2, dj: Vec2, r: f64) -> Option<PairHit> {
    let dp = pj - pi;
    let dv = dj - di;
    let gap = dp.len();
    // How deep continued relative motion would carry them: the closest
    // approach on the relative line. A path whose closest approach is
    // within CONTACT_EPSILON of `r` only grazes, whatever rounding does to
    // the discriminant below (review M1).
    let a = dv.dot(dv);
    let b = dp.dot(dv);
    if a == 0.0 || b >= 0.0 {
        return None;
    }
    let closest = (dp + dv * (-b / a)).len();
    if r - closest <= CONTACT_EPSILON {
        return None;
    }
    // Coincident centres give b = 0 and never reach here, so dp is nonzero
    // in the touching case.
    let (t, q) = if gap - r <= CONTACT_EPSILON {
        (0.0, dp)
    } else {
        let c = dp.dot(dp) - r * r;
        // Non-negative in exact arithmetic once closest < r.
        let disc = (b * b - a * c).max(0.0);
        let t = (-b - disc.sqrt()) / a;
        (t, dp + dv * t)
    };
    let len = q.len();
    if len == 0.0 {
        return None;
    }
    let nv = q * (1.0 / len);
    // Each unit's own approach, computed once; their sum decides whether
    // this is a contact, and the same two numbers decide who stops (N1).
    let approach_i = di.dot(nv);
    let approach_j = -dj.dot(nv);
    (approach_i + approach_j > TANGENT_EPSILON).then_some(PairHit {
        at: t,
        n: nv,
        approach_i,
        approach_j,
    })
}

/// Earliest contact of a moving disc with a static shape.
fn shape_contact(shape: &Shape, p: Vec2, d: Vec2, r: f64) -> Option<(f64, Vec2)> {
    let still = Vec2::default();
    match shape {
        Shape::Circle(c) => pair_contact(p, d, c.centre, still, r + c.radius).map(|h| (h.at, h.n)),
        Shape::Polygon(poly) => polygon_contact(poly, p, d, r),
    }
}

/// Earliest time a disc of radius `r` at `p` moving by `d` touches a convex
/// polygon while moving into it faster than [`TANGENT_EPSILON`]: the moving
/// centre's first entry into the polygon grown by `r` (each edge pushed out
/// by `r`, each vertex a disc of radius `r`). Returns the time and the unit
/// vector from the centre toward the polygon.
fn polygon_contact(poly: &ConvexPolygon, p: Vec2, d: Vec2, r: f64) -> Option<(f64, Vec2)> {
    if d.x == 0.0 && d.y == 0.0 {
        return None;
    }
    if poly.dist_to_point(p) - r <= CONTACT_EPSILON {
        // Touching already: a contact only if moving inward.
        let q = poly.closest_boundary_point(p);
        let toward = if poly.contains(p) { p - q } else { q - p };
        let len = toward.len();
        let nv = if len > 0.0 {
            toward * (1.0 / len)
        } else {
            d * (1.0 / d.len())
        };
        return (d.dot(nv) > TANGENT_EPSILON).then_some((0.0, nv));
    }
    let mut best: Option<(f64, Vec2)> = None;
    let mut take = |h: (f64, Vec2)| {
        if h.0 >= 0.0 && best.is_none_or(|b| h.0 < b.0) {
            best = Some(h);
        }
    };
    for (a, b) in poly.edges() {
        let e = b - a;
        let len = e.len();
        let out = Vec2::new(e.y, -e.x) * (1.0 / len); // outward for positive winding
        let dn = d.dot(out);
        let h = (p - a).dot(out);
        if dn < -TANGENT_EPSILON && h > r {
            let t = (r - h) / dn;
            let s = ((p + d * t) - a).dot(e) / len;
            if (0.0..=len).contains(&s) {
                take((t, -out));
            }
        }
    }
    for &v in poly.vertices() {
        if let Some(h) = pair_contact(p, d, v, Vec2::default(), r) {
            take((h.at, h.n));
        }
    }
    best
}

/// Sets a body's speed to zero, as entering stun or becoming disabled does
/// (ref-6 §5). The state hook sprint 002's stun will call.
pub fn halt(body: &mut Body) {
    body.speed = 0.0;
    body.velocity = Vec2::default();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Rect;
    use crate::reference;
    use crate::unit::Rules;

    fn mob(spec: &UnitSpec) -> Mobility {
        Mobility::of(spec)
    }

    fn body_of(spec: &UnitSpec, x: f64, y: f64, heading: f64) -> Body {
        Body {
            pos: Vec2::new(x, y),
            heading,
            speed: 0.0,
            energy: spec.energy_capacity,
            radius: spec.radius,
            mobility: mob(spec),
            velocity: Vec2::default(),
        }
    }

    fn trooper() -> UnitSpec {
        Rules::ref8().build_trooper()
    }

    fn open() -> Surroundings<'static> {
        Surroundings {
            width: 1400.0,
            height: 900.0,
            ..Default::default()
        }
    }

    fn go(speed: f64) -> Option<MoveCommand> {
        Some(MoveCommand {
            target_speed: speed,
            turn: 0.0,
        })
    }

    #[test]
    fn step_1_clamps_speed_and_turn() {
        let t = trooper();
        let mut b = body_of(&t, 500.0, 500.0, 0.0);
        b.speed = t.top_speed;
        let (h, s) = plan(
            &b,
            MoveCommand {
                target_speed: 99.0,
                turn: 1.0,
            },
        );
        assert_eq!(s, t.top_speed);
        assert_eq!(h, t.turn_rate);
        b.speed = -t.reverse_speed;
        let (h, s) = plan(
            &b,
            MoveCommand {
                target_speed: -99.0,
                turn: -1.0,
            },
        );
        assert_eq!(s, -t.reverse_speed);
        assert_eq!(h, -t.turn_rate);
    }

    #[test]
    fn step_2_accelerates_and_brakes_by_at_most_vmax_over_15() {
        let t = trooper();
        let b = body_of(&t, 500.0, 500.0, 0.0);
        let (_, s) = plan(
            &b,
            MoveCommand {
                target_speed: 10.0,
                turn: 0.0,
            },
        );
        assert_eq!(s, t.top_speed / 15.0);
        let mut b = body_of(&t, 500.0, 500.0, 0.0);
        b.speed = t.top_speed;
        let (_, s) = plan(
            &b,
            MoveCommand {
                target_speed: 0.0,
                turn: 0.0,
            },
        );
        assert_eq!(s, t.top_speed - t.top_speed / 15.0);
    }

    #[test]
    fn step_3_an_empty_unit_stops_at_once_overriding_braking() {
        let t = trooper();
        let mut b = body_of(&t, 500.0, 500.0, 0.0);
        b.speed = t.top_speed;
        b.energy = 0.0;
        let (_, s) = plan(&b, go(t.top_speed).unwrap());
        assert_eq!(s, 0.0);
        // Partly empty: cut to what it can pay for, sign kept.
        b.energy = 0.5;
        b.speed = -t.reverse_speed;
        let (_, s) = plan(&b, go(-t.reverse_speed).unwrap());
        assert_eq!(s, -(0.5 / t.energy_per_metre));
    }

    /// korg:5558 A1: whatever its heading, a unit that ends a movement
    /// step at rest has positive-zero speed and velocity, including an
    /// empty unit cut off in reverse (whose planned speed is `-0.0`).
    #[test]
    fn a_unit_at_rest_has_positive_zero_speed_and_velocity() {
        let t = trooper();
        for heading in [0.0, PI, -PI, 3.0 * PI / 4.0, -PI / 4.0, 2.0] {
            for (speed, energy, cmd) in [
                (0.0, 100.0, None),
                (0.0, 100.0, go(0.0)),
                (-t.reverse_speed, 0.0, go(-t.reverse_speed)),
            ] {
                let mut b = vec![body_of(&t, 500.0, 500.0, heading)];
                b[0].speed = speed;
                b[0].energy = energy;
                resolve_movement(&open(), &mut b, &[cmd]);
                let bits = (
                    b[0].speed.to_bits(),
                    b[0].velocity.x.to_bits(),
                    b[0].velocity.y.to_bits(),
                );
                assert_eq!(bits, (0, 0, 0), "heading {heading}, speed {speed}");
            }
        }
    }

    #[test]
    fn energy_is_charged_per_metre_actually_travelled() {
        let t = trooper();
        let mut bodies = vec![body_of(&t, 500.0, 500.0, 0.0)];
        bodies[0].speed = 1.0;
        let out = resolve_movement(&open(), &mut bodies, &[go(1.0)]);
        assert_eq!(out[0].distance, 1.0);
        assert_eq!(out[0].energy_spent, 0.004 * 167.0);
        assert_eq!(bodies[0].energy, t.energy_capacity - 0.004 * 167.0);
        assert_eq!(bodies[0].pos, Vec2::new(501.0, 500.0));
        // Stopped by a wall halfway: charged for half.
        let wall = Shape::Polygon(
            Rect::from_corners(Vec2::new(509.5, 0.0), Vec2::new(600.0, 900.0))
                .to_polygon()
                .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&wall],
            ..open()
        };
        let mut bodies = vec![body_of(&t, 501.0, 500.0, 0.0)];
        bodies[0].speed = 1.0;
        let out = resolve_movement(&env, &mut bodies, &[go(1.0)]);
        assert!((out[0].distance - 0.5).abs() < 1e-12);
        assert!((out[0].energy_spent - 0.5 * 0.004 * 167.0).abs() < 1e-12);
        assert_eq!(out[0].stopped_by, vec![Stop::Obstacle(0)]);
        assert_eq!(bodies[0].speed, 0.0);
        assert_eq!(bodies[0].velocity, Vec2::default());
    }

    #[test]
    fn turning_costs_nothing_and_reverse_costs_the_same() {
        let t = trooper();
        let mut a = vec![body_of(&t, 500.0, 500.0, 0.0)];
        resolve_movement(
            &open(),
            &mut a,
            &[Some(MoveCommand {
                target_speed: 0.0,
                turn: 0.2,
            })],
        );
        assert_eq!(a[0].energy, t.energy_capacity);
        let mut f = vec![body_of(&t, 500.0, 500.0, 0.0)];
        let mut r = vec![body_of(&t, 500.0, 500.0, 0.0)];
        let of = resolve_movement(&open(), &mut f, &[go(1.0)]);
        let or = resolve_movement(&open(), &mut r, &[go(-1.0)]);
        assert_eq!(of[0].energy_spent, or[0].energy_spent);
        assert_eq!(f[0].pos.x - 500.0, 500.0 - r[0].pos.x);
    }

    #[test]
    fn the_field_edge_stops_a_unit_and_it_can_leave_along_or_away() {
        let t = trooper();
        let mut b = vec![body_of(&t, 1400.0 - 8.0 - 0.5, 450.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&open(), &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, vec![Stop::Edge]);
        assert!((b[0].pos.x - (1400.0 - 8.0)).abs() < 1e-9);
        // Touching the edge: moving into it goes nowhere; along it is fine.
        let out = resolve_movement(&open(), &mut b, &[go(1.0)]);
        assert_eq!(out[0].distance, 0.0);
        b[0].heading = PI / 2.0; // up the screen, along the edge
        b[0].speed = 1.0;
        let out = resolve_movement(&open(), &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, vec![]);
        assert_eq!(out[0].distance, 1.0);
    }

    #[test]
    fn circles_triangles_and_closed_pads_stop_a_unit() {
        let t = trooper();
        let circle = Shape::Circle(Circle {
            centre: Vec2::new(520.0, 500.0),
            radius: 10.0,
        });
        let env = Surroundings {
            obstacles: vec![&circle],
            ..open()
        };
        let mut b = vec![body_of(&t, 501.5, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, vec![Stop::Obstacle(0)]);
        assert!((b[0].pos.x - 502.0).abs() < 1e-9);

        // A triangle met at a vertex.
        let tri = Shape::Polygon(
            ConvexPolygon::new(vec![
                Vec2::new(510.0, 500.0),
                Vec2::new(530.0, 490.0),
                Vec2::new(530.0, 510.0),
            ])
            .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&tri],
            ..open()
        };
        let mut b = vec![body_of(&t, 501.5, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, vec![Stop::Obstacle(0)]);
        assert!((b[0].pos.x - 502.0).abs() < 1e-9);

        let env = Surroundings {
            closed_pads: vec![Circle {
                centre: Vec2::new(522.0, 500.0),
                radius: 12.0,
            }],
            ..open()
        };
        let mut b = vec![body_of(&t, 501.5, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, vec![Stop::Pad(0)]);
        assert!((b[0].pos.x - 502.0).abs() < 1e-9);
    }

    #[test]
    fn sliding_along_a_wall_is_free_and_moving_into_it_is_not() {
        let t = trooper();
        let wall = Shape::Polygon(
            Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(1400.0, 492.0))
                .to_polygon()
                .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&wall],
            ..open()
        };
        // Touching the wall's lower face (y = 492) from below.
        let mut b = vec![body_of(&t, 500.0, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!((out[0].distance, out[0].stopped()), (1.0, false));
        // Angled up the screen into the wall: stops where it is.
        b[0].heading = 0.3;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].distance, 0.0);
        assert_eq!(out[0].stopped_by, vec![Stop::Obstacle(0)]);
        // Angled away: free.
        b[0].heading = -0.3;
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, vec![]);
    }

    #[test]
    fn head_on_units_stop_and_then_reverse_apart() {
        let t = trooper();
        // Radii 8 + 8, centres 18 apart, each moving 1.5 toward the other:
        // the 2 m gap closes at 3 m/tick, so they touch after 2/3 tick.
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 518.0, 500.0, PI),
        ];
        b[0].speed = 1.5;
        b[1].speed = 1.5;
        let out = resolve_movement(&open(), &mut b, &[go(1.5), go(1.5)]);
        assert_eq!(out[0].stopped_by, vec![Stop::Body(1)]);
        assert_eq!(out[1].stopped_by, vec![Stop::Body(0)]);
        assert!((b[0].pos.dist(b[1].pos) - 16.0).abs() < 1e-9);
        assert_eq!((b[0].speed, b[1].speed), (0.0, 0.0));
        // Still pushing: nothing moves.
        let out = resolve_movement(&open(), &mut b, &[go(1.0), go(1.0)]);
        assert_eq!((out[0].distance, out[1].distance), (0.0, 0.0));
        // Reversing: they separate.
        let out = resolve_movement(&open(), &mut b, &[go(-1.0), go(-1.0)]);
        assert!(out[0].distance > 0.0 && out[1].distance > 0.0);
        assert_eq!((out[0].stopped(), out[1].stopped()), (false, false));
        assert!(b[0].pos.dist(b[1].pos) > 16.0);
    }

    #[test]
    fn touching_units_can_slide_past_each_other() {
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, PI / 2.0),
            body_of(&t, 516.0, 500.0, -PI / 2.0),
        ];
        b[0].speed = 1.0;
        b[1].speed = 1.0;
        let out = resolve_movement(&open(), &mut b, &[go(1.0), go(1.0)]);
        assert_eq!((out[0].stopped(), out[1].stopped()), (false, false));
        assert_eq!((out[0].distance, out[1].distance), (1.0, 1.0));
    }

    #[test]
    fn a_unit_running_into_a_stationary_one_stops_both_are_zero() {
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 517.0, 500.0, 0.0),
        ];
        b[0].speed = 1.5;
        let out = resolve_movement(&open(), &mut b, &[go(1.5), None]);
        assert_eq!(out[0].stopped_by, vec![Stop::Body(1)]);
        assert_eq!(out[1].distance, 0.0);
        assert!((b[0].pos.x - 501.0).abs() < 1e-9);
    }

    #[test]
    fn a_stopped_unit_stays_stopped_while_the_rest_carry_on() {
        // A and B collide early; C, moving freely, uses the whole tick.
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 517.0, 500.0, PI),
            body_of(&t, 500.0, 700.0, 0.0),
        ];
        for x in b.iter_mut() {
            x.speed = 1.5;
        }
        let out = resolve_movement(&open(), &mut b, &[go(1.5), go(1.5), go(1.5)]);
        // Gap 1 m closing at 3 m/tick: contact after a third of a tick.
        assert!((out[0].distance - 0.5).abs() < 1e-9);
        assert!((out[1].distance - 0.5).abs() < 1e-9);
        assert_eq!(out[2].distance, 1.5);
        assert_eq!(b[2].pos, Vec2::new(501.5, 700.0));
    }

    #[test]
    fn a_crowd_terminates_and_never_overlaps() {
        // 24 scouts (radius 3) in a ring of radius 30, 7.85 m apart, all
        // driving to the centre at once: they jam within a few ticks.
        let s = Rules::ref8().build_scout();
        let n = 24;
        let mut b: Vec<Body> = (0..n)
            .map(|k| {
                let a = TAU * k as f64 / n as f64;
                let p = Vec2::new(700.0, 450.0) + Vec2::from_heading(a) * 30.0;
                let mut x = body_of(&s, p.x, p.y, wrap_heading(a + PI));
                x.speed = 3.5;
                x
            })
            .collect();
        for _ in 0..20 {
            let cmds = vec![go(3.5); n];
            resolve_movement(&open(), &mut b, &cmds);
            for i in 0..n {
                for j in i + 1..n {
                    let gap = b[i].pos.dist(b[j].pos) - 6.0;
                    assert!(gap > -1e-6, "overlap {gap} between {i} and {j}");
                }
            }
        }
    }

    /// Ordering: the same bodies listed in any order give bit-identical
    /// results for each body.
    #[test]
    fn body_order_does_not_change_any_result() {
        let rules = Rules::ref8();
        let specs = [
            rules.build_trooper(),
            rules.build_scout(),
            rules.build(&reference::heavy()).unwrap(),
            rules.build(&reference::skirmisher()).unwrap(),
            rules.build(&reference::twin_beam_runner()).unwrap(),
        ];
        let wall = Shape::Polygon(
            Rect::from_corners(Vec2::new(560.0, 380.0), Vec2::new(600.0, 520.0))
                .to_polygon()
                .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&wall],
            closed_pads: vec![Circle {
                centre: Vec2::new(500.0, 560.0),
                radius: 12.0,
            }],
            ..open()
        };
        let mut base: Vec<Body> = vec![
            body_of(&specs[0], 520.0, 450.0, 0.0),
            body_of(&specs[1], 545.0, 452.0, PI),
            body_of(&specs[2], 500.0, 520.0, -PI / 2.0),
            body_of(&specs[3], 540.0, 470.0, 2.5),
            body_of(&specs[4], 535.0, 400.0, 0.0),
        ];
        for x in base.iter_mut() {
            x.speed = x.mobility.top_speed;
        }
        let cmds: Vec<Option<MoveCommand>> = vec![
            go(9.0),
            Some(MoveCommand {
                target_speed: 9.0,
                turn: 0.1,
            }),
            go(9.0),
            go(-9.0),
            go(9.0),
        ];
        let run = |order: &[usize]| -> Vec<(Body, Vec<MoveOutcome>)> {
            let mut result: Vec<(Option<Body>, Vec<MoveOutcome>)> =
                vec![(None, vec![]); order.len()];
            let mut bodies: Vec<Body> = order.iter().map(|&i| base[i].clone()).collect();
            for _ in 0..30 {
                let c: Vec<_> = order.iter().map(|&i| cmds[i]).collect();
                let out = resolve_movement(&env, &mut bodies, &c);
                for (k, &i) in order.iter().enumerate() {
                    // Map body-index stops back to original ids.
                    let mut o = out[k].clone();
                    for s in o.stopped_by.iter_mut() {
                        if let Stop::Body(j) = *s {
                            *s = Stop::Body(order[j]);
                        }
                    }
                    o.stopped_by.sort_by_key(|&s| stop_rank(s));
                    result[i].0 = Some(bodies[k].clone());
                    result[i].1.push(o);
                }
            }
            result.into_iter().map(|(b, o)| (b.unwrap(), o)).collect()
        };
        let a = run(&[0, 1, 2, 3, 4]);
        // The scene exercises every kind of stop, so the comparison means
        // something.
        let stops: Vec<Stop> = a
            .iter()
            .flat_map(|(_, o)| o.iter().flat_map(|x| x.stopped_by.clone()))
            .collect();
        assert!(stops.iter().any(|s| matches!(s, Stop::Body(_))));
        assert!(stops.iter().any(|s| matches!(s, Stop::Obstacle(_))));
        assert!(stops.iter().any(|s| matches!(s, Stop::Pad(_))));
        for order in [[4, 3, 2, 1, 0], [2, 0, 4, 1, 3], [1, 4, 0, 3, 2]] {
            assert_eq!(run(&order), a, "{order:?}");
        }
    }

    #[test]
    fn recharge_is_capped() {
        assert_eq!(recharge(99.5, 100.0, 1.2), 100.0);
        assert_eq!(recharge(10.0, 100.0, 1.2), 11.2);
    }

    #[test]
    fn a_unit_that_can_pay_runs_indefinitely_and_one_that_cannot_slows() {
        // ref-6 §5: a fast design with a small plant sprints, then slows.
        let rules = Rules::ref8();
        let runner = rules.build(&reference::twin_beam_runner()).unwrap();
        let mut b = vec![body_of(&runner, 100.0, 100.0, 0.0)];
        let mut env = open();
        env.width = 1e7;
        let mut slowest_late = f64::INFINITY;
        for tick in 0..2000 {
            b[0].energy = recharge(b[0].energy, runner.energy_capacity, runner.recharge);
            resolve_movement(&env, &mut b, &[go(runner.top_speed)]);
            if tick > 1500 {
                slowest_late = slowest_late.min(b[0].speed);
            }
        }
        // Sustainable speed: recharge ÷ energy per metre.
        let sustainable = runner.recharge / runner.energy_per_metre;
        assert!(sustainable < runner.top_speed);
        assert!((slowest_late - sustainable).abs() < 1e-6);

        // The positive case: a Trooper's plant pays for its top speed, so it
        // reaches it and holds it through the late interval.
        let trooper = rules.build_trooper();
        assert!(trooper.recharge / trooper.energy_per_metre >= trooper.top_speed);
        let mut b = vec![body_of(&trooper, 100.0, 100.0, 0.0)];
        for tick in 0..2000 {
            b[0].energy = recharge(b[0].energy, trooper.energy_capacity, trooper.recharge);
            let out = resolve_movement(&env, &mut b, &[go(trooper.top_speed)]);
            if tick > 1500 {
                assert_eq!(b[0].speed, trooper.top_speed, "tick {tick}");
                assert_eq!(out[0].distance, trooper.top_speed);
            }
        }
    }

    #[test]
    fn halt_is_the_stun_hook() {
        let t = trooper();
        let mut b = body_of(&t, 500.0, 500.0, 1.0);
        b.speed = 1.2;
        b.velocity = Vec2::from_heading(1.0) * 1.2;
        halt(&mut b);
        assert_eq!(b.speed, 0.0);
        assert_eq!(b.velocity, Vec2::default());
        assert_eq!(b.heading, 1.0);
    }
}

/// Checkpoint 2 review findings M1 to M3 and council ruling O1 (ref-6 §5).
#[cfg(test)]
mod cp2_tests {
    use super::*;
    use crate::unit::Rules;

    /// Every stopping contact reported for an outcome, canonically sorted.
    fn stops_of(o: &MoveOutcome) -> Vec<Stop> {
        let mut v: Vec<Stop> = o.stopped_by.clone();
        v.sort_by_key(|&s| stop_rank(s));
        v
    }

    fn free(x: f64, y: f64, heading: f64, speed: f64, radius: f64) -> Body {
        Body {
            pos: Vec2::new(x, y),
            heading,
            speed,
            energy: 1e9,
            radius,
            mobility: Mobility {
                top_speed: 4.0,
                acceleration: 4.0,
                reverse_speed: 2.0,
                turn_rate: PI,
                energy_per_metre: 0.01,
            },
            velocity: Vec2::default(),
        }
    }

    fn field() -> Surroundings<'static> {
        Surroundings {
            width: 1400.0,
            height: 900.0,
            ..Default::default()
        }
    }

    fn go(speed: f64) -> Option<MoveCommand> {
        Some(MoveCommand {
            target_speed: speed,
            turn: 0.0,
        })
    }

    fn pads(a: Vec2, b: Vec2) -> Surroundings<'static> {
        Surroundings {
            closed_pads: vec![
                Circle {
                    centre: a,
                    radius: 12.0,
                },
                Circle {
                    centre: b,
                    radius: 12.0,
                },
            ],
            ..field()
        }
    }

    /// M1: the Crossroads case. Two closed pads 30 m apart leave a 6 m gap;
    /// an XS scout (radius 3) through its middle grazes both exactly at
    /// half a tick and must pass.
    #[test]
    fn m1_a_scout_passes_exactly_between_two_closed_pads() {
        let scout = Rules::ref8().build_scout();
        let env = pads(Vec2::new(165.0, 435.0), Vec2::new(165.0, 465.0));
        let mut b = vec![free(164.0, 450.0, 0.0, 2.0, scout.radius)];
        let out = resolve_movement(&env, &mut b, &[go(2.0)]);
        assert_eq!(stops_of(&out[0]), vec![]);
        assert_eq!(b[0].pos, Vec2::new(166.0, 450.0));
        assert_eq!(b[0].speed, 2.0);
        // 0.2 m narrower, approached from clear of both: it hits both.
        let env = pads(Vec2::new(165.0, 435.1), Vec2::new(165.0, 464.9));
        let mut b = vec![free(162.0, 450.0, 0.0, 4.0, scout.radius)];
        assert!(b[0].pos.dist(Vec2::new(165.0, 435.1)) > 15.0);
        let out = resolve_movement(&env, &mut b, &[go(4.0)]);
        assert_eq!(stops_of(&out[0]), vec![Stop::Pad(0), Stop::Pad(1)]);
        assert_eq!(b[0].speed, 0.0);
    }

    /// M1 between bodies: closest approach exactly the sum of radii.
    #[test]
    fn m1_a_unit_grazing_another_passes() {
        let mut b = vec![
            free(497.0, 500.0, 0.0, 4.0, 8.0),
            free(499.0, 516.0, 0.0, 0.0, 8.0),
        ];
        let out = resolve_movement(&field(), &mut b, &[go(4.0), None]);
        assert_eq!(stops_of(&out[0]), vec![]);
        assert_eq!(b[0].pos, Vec2::new(501.0, 500.0));
        let mut b = vec![
            free(497.0, 500.0, 0.0, 4.0, 8.0),
            free(499.0, 515.9, 0.0, 0.0, 8.0),
        ];
        assert!(b[0].pos.dist(b[1].pos) > 16.0);
        let out = resolve_movement(&field(), &mut b, &[go(4.0), None]);
        assert_eq!(stops_of(&out[0]), vec![Stop::Body(1)]);
    }

    /// M1 at a polygon corner: the unit passes the corner exactly at its
    /// radius and then runs along the top face.
    #[test]
    fn m1_a_unit_grazing_a_polygon_corner_passes() {
        let block = |top: f64| {
            Shape::Polygon(
                crate::geom::Rect::from_corners(Vec2::new(500.5, top), Vec2::new(520.0, 530.0))
                    .to_polygon()
                    .unwrap(),
            )
        };
        let exact = block(508.0);
        let env = Surroundings {
            obstacles: vec![&exact],
            ..field()
        };
        let mut b = vec![free(500.0, 500.0, 0.0, 1.0, 8.0)];
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(stops_of(&out[0]), vec![]);
        assert_eq!(b[0].pos, Vec2::new(501.0, 500.0));
        let deeper = block(507.99);
        let env = Surroundings {
            obstacles: vec![&deeper],
            ..field()
        };
        let mut b = vec![free(500.0, 500.0, 0.0, 1.0, 8.0)];
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(stops_of(&out[0]), vec![Stop::Obstacle(0)]);
    }

    /// M2: A reaches the field edge exactly at the end of the tick. A
    /// collision between B and C a third of the way through must not
    /// change anything about A.
    #[test]
    fn m2_an_unrelated_collision_does_not_change_an_end_of_tick_stop() {
        let a = free(1391.0, 300.0, 0.0, 1.0, 8.0);
        let mut alone = vec![a.clone()];
        let out_alone = resolve_movement(&field(), &mut alone, &[go(1.0)]);
        assert_eq!(stops_of(&out_alone[0]), vec![Stop::Edge]);
        assert_eq!(alone[0].speed, 0.0);
        let mut three = vec![
            a,
            free(500.0, 500.0, 0.0, 1.5, 8.0),
            free(517.0, 500.0, PI, 1.5, 8.0),
        ];
        let out = resolve_movement(&field(), &mut three, &[go(1.0), go(1.5), go(1.5)]);
        assert_eq!(out[0], out_alone[0]);
        assert_eq!(three[0], alone[0]);
    }

    /// M3: A meets B and C at the same instant. What is reported must not
    /// depend on which of B and C is listed first.
    #[test]
    fn m3_simultaneous_contacts_are_reported_whatever_the_order() {
        let a = free(99.0, 100.0, 0.0, 2.0, 5.0);
        let b = free(106.0, 108.0, 0.0, 0.0, 5.0);
        let c = free(106.0, 92.0, 0.0, 0.0, 5.0);
        let run = |order: [usize; 3]| {
            let all = [a.clone(), b.clone(), c.clone()];
            let mut bodies: Vec<Body> = order.iter().map(|&i| all[i].clone()).collect();
            let cmds: Vec<_> = order
                .iter()
                .map(|&i| if i == 0 { go(2.0) } else { None })
                .collect();
            let out = resolve_movement(&field(), &mut bodies, &cmds);
            let k = order.iter().position(|&i| i == 0).unwrap();
            let mut s: Vec<Stop> = stops_of(&out[k])
                .into_iter()
                .map(|s| match s {
                    Stop::Body(j) => Stop::Body(order[j]),
                    other => other,
                })
                .collect();
            s.sort_by_key(|&s| stop_rank(s));
            (s, bodies[k].clone())
        };
        let first = run([0, 1, 2]);
        assert_eq!(first.0, vec![Stop::Body(1), Stop::Body(2)]);
        assert_eq!(first.1.pos, Vec2::new(100.0, 100.0));
        for order in [[0, 2, 1], [1, 0, 2], [2, 1, 0], [1, 2, 0], [2, 0, 1]] {
            assert_eq!(run(order), first, "{order:?}");
        }
    }

    /// O1 (ref-6 §5): only a unit whose own velocity points toward the
    /// other stops. Two Troopers 16.5 m apart at 1.5 and 0.5 m/tick touch
    /// at half a tick: the rear has gone 0.75 m and stops; the front goes
    /// its full 0.5 m and keeps its speed.
    #[test]
    fn o1_in_a_rear_end_contact_only_the_rear_unit_stops() {
        let t = Rules::ref8().build_trooper();
        let mut b = vec![
            free(500.0, 500.0, 0.0, 1.5, t.radius),
            free(516.5, 500.0, 0.0, 0.5, t.radius),
        ];
        let out = resolve_movement(&field(), &mut b, &[go(1.5), go(0.5)]);
        assert_eq!(stops_of(&out[0]), vec![Stop::Body(1)]);
        assert_eq!(stops_of(&out[1]), vec![]);
        assert_eq!(out[0].distance, 0.75);
        assert_eq!(out[1].distance, 0.5);
        assert_eq!((b[0].speed, b[1].speed), (0.0, 0.5));
        assert_eq!(b[0].pos, Vec2::new(500.75, 500.0));
        assert_eq!(b[1].pos, Vec2::new(517.0, 500.0));
    }

    /// All orderings of `0..n`.
    fn permutations(n: usize) -> Vec<Vec<usize>> {
        if n == 0 {
            return vec![vec![]];
        }
        let mut out = Vec::new();
        for p in permutations(n - 1) {
            for k in 0..=p.len() {
                let mut q = p.clone();
                q.insert(k, n - 1);
                out.push(q);
            }
        }
        out
    }

    /// Runs `ticks` of commands on `bodies` listed in `order`, and returns
    /// each original body's final state and outcomes, with body stops
    /// mapped back to original indices.
    fn run_in_order(
        env: &Surroundings,
        bodies: &[Body],
        ticks: &[Vec<Option<MoveCommand>>],
        order: &[usize],
    ) -> Vec<(Body, Vec<MoveOutcome>)> {
        let mut list: Vec<Body> = order.iter().map(|&i| bodies[i].clone()).collect();
        let mut outs: Vec<Vec<MoveOutcome>> = vec![Vec::new(); bodies.len()];
        for cmds in ticks {
            let c: Vec<_> = order.iter().map(|&i| cmds[i]).collect();
            let out = resolve_movement(env, &mut list, &c);
            for (k, &i) in order.iter().enumerate() {
                let mut o = out[k].clone();
                for s in o.stopped_by.iter_mut() {
                    if let Stop::Body(j) = *s {
                        *s = Stop::Body(order[j]);
                    }
                }
                o.stopped_by.sort_by_key(|&s| stop_rank(s));
                outs[i].push(o);
            }
        }
        let mut finals: Vec<Option<Body>> = vec![None; bodies.len()];
        for (k, &i) in order.iter().enumerate() {
            finals[i] = Some(list[k].clone());
        }
        finals.into_iter().map(Option::unwrap).zip(outs).collect()
    }

    /// Runs a scenario in every body order and checks every order gives
    /// bit-identical results; returns them.
    fn every_order(
        env: &Surroundings,
        bodies: &[Body],
        ticks: &[Vec<Option<MoveCommand>>],
    ) -> Vec<(Body, Vec<MoveOutcome>)> {
        let canonical: Vec<usize> = (0..bodies.len()).collect();
        let first = run_in_order(env, bodies, ticks, &canonical);
        for order in permutations(bodies.len()) {
            assert_eq!(run_in_order(env, bodies, ticks, &order), first, "{order:?}");
        }
        first
    }

    fn wall_at_520() -> Shape {
        Shape::Polygon(
            crate::geom::Rect::from_corners(Vec2::new(520.0, 0.0), Vec2::new(600.0, 900.0))
                .to_polygon()
                .unwrap(),
        )
    }

    /// The independent unit every chain test carries: it must get its whole
    /// movement allowance.
    fn bystander() -> Body {
        free(300.0, 700.0, 0.0, 2.0, 8.0)
    }

    fn check_bystander(r: &(Body, Vec<MoveOutcome>), ticks: usize) {
        assert_eq!(r.0.pos, Vec2::new(300.0 + 2.0 * ticks as f64, 700.0));
        assert_eq!(r.0.speed, 2.0);
        assert!(r.1.iter().all(|o| !o.stopped() && o.distance == 2.0));
    }

    /// M7 case 1: A reaches the wall; B, following, reaches the newly
    /// stationary A later in the same tick.
    #[test]
    fn m7_a_follower_reaches_a_unit_the_wall_has_just_stopped() {
        let wall = wall_at_520();
        let env = Surroundings {
            obstacles: vec![&wall],
            ..field()
        };
        let bodies = [
            free(511.0, 300.0, 0.0, 2.0, 8.0),
            free(494.5, 300.0, 0.0, 2.0, 8.0),
            bystander(),
        ];
        let r = every_order(&env, &bodies, &[vec![go(2.0), go(2.0), go(2.0)]]);
        // A touches the wall (x = 512) at half a tick.
        assert_eq!(r[0].0.pos, Vec2::new(512.0, 300.0));
        assert_eq!(r[0].1[0].stopped_by, vec![Stop::Obstacle(0)]);
        assert_eq!((r[0].1[0].distance, r[0].1[0].energy_spent), (1.0, 0.01));
        // B is then 0.5 m short of A and closes it in a quarter tick more.
        assert_eq!(r[1].0.pos, Vec2::new(496.0, 300.0));
        assert_eq!(r[1].1[0].stopped_by, vec![Stop::Body(0)]);
        assert_eq!((r[1].1[0].distance, r[1].1[0].energy_spent), (1.5, 0.015));
        assert_eq!((r[0].0.speed, r[1].0.speed), (0.0, 0.0));
        check_bystander(&r[2], 1);
    }

    /// M7 case 2: three touching units drive at a wall together. The wall
    /// stops the front one, which stops the next at the same instant, and
    /// so on: a succession of zero-time contacts.
    #[test]
    fn m7_a_touching_column_stops_together_at_a_wall() {
        let wall = wall_at_520();
        let env = Surroundings {
            obstacles: vec![&wall],
            ..field()
        };
        let bodies = [
            free(511.0, 300.0, 0.0, 2.0, 8.0),
            free(495.0, 300.0, 0.0, 2.0, 8.0),
            free(479.0, 300.0, 0.0, 2.0, 8.0),
            bystander(),
        ];
        let r = every_order(&env, &bodies, &[vec![go(2.0); 4]]);
        assert_eq!(r[0].0.pos, Vec2::new(512.0, 300.0));
        assert_eq!(r[1].0.pos, Vec2::new(496.0, 300.0));
        assert_eq!(r[2].0.pos, Vec2::new(480.0, 300.0));
        assert_eq!(r[0].1[0].stopped_by, vec![Stop::Obstacle(0)]);
        assert_eq!(r[1].1[0].stopped_by, vec![Stop::Body(0)]);
        assert_eq!(r[2].1[0].stopped_by, vec![Stop::Body(1)]);
        for x in &r[..3] {
            assert_eq!(
                (x.0.speed, x.1[0].distance, x.1[0].energy_spent),
                (0.0, 1.0, 0.01)
            );
        }
        check_bystander(&r[3], 1);
    }

    /// M7 case 3: two opposing units reach a third at the same instant. Both
    /// stop; the third, not moving toward either, is unaffected.
    #[test]
    fn m7_two_units_reach_a_third_at_once() {
        let bodies = [
            free(483.0, 300.0, 0.0, 2.0, 8.0),
            free(500.0, 300.0, 0.0, 0.0, 8.0),
            free(517.0, 300.0, PI, 2.0, 8.0),
            bystander(),
        ];
        let r = every_order(
            &field(),
            &bodies,
            &[vec![go(2.0), go(0.0), go(2.0), go(2.0)]],
        );
        assert_eq!(r[0].0.pos, Vec2::new(484.0, 300.0));
        assert_eq!(r[2].0.pos, Vec2::new(516.0, 300.0));
        assert_eq!(r[0].1[0].stopped_by, vec![Stop::Body(1)]);
        assert_eq!(r[2].1[0].stopped_by, vec![Stop::Body(1)]);
        assert_eq!(r[1].1[0].stopped_by, vec![]);
        assert_eq!(r[1].0.pos, Vec2::new(500.0, 300.0));
        for x in [&r[0], &r[2]] {
            assert_eq!(
                (x.0.speed, x.1[0].distance, x.1[0].energy_spent),
                (0.0, 1.0, 0.01)
            );
        }
        check_bystander(&r[3], 1);
    }

    /// M7 case 4: A is pinned between the wall and B, both pushing; next
    /// tick A turns to drive along the wall and goes its full distance.
    #[test]
    fn m7_a_pinned_unit_can_slide_out_along_the_wall() {
        let wall = wall_at_520();
        let env = Surroundings {
            obstacles: vec![&wall],
            ..field()
        };
        let bodies = [
            free(512.0, 300.0, 0.0, 0.0, 8.0),
            free(496.0, 300.0, 0.0, 0.0, 8.0),
            bystander(),
        ];
        let up = Some(MoveCommand {
            target_speed: 1.0,
            turn: PI / 2.0,
        });
        let r = every_order(
            &env,
            &bodies,
            &[vec![go(1.0), go(1.0), go(2.0)], vec![up, None, go(2.0)]],
        );
        // Tick 1: both push and go nowhere.
        assert_eq!(r[0].1[0].stopped_by, vec![Stop::Obstacle(0)]);
        assert_eq!(r[1].1[0].stopped_by, vec![Stop::Body(0)]);
        assert_eq!((r[0].1[0].distance, r[1].1[0].distance), (0.0, 0.0));
        // Tick 2: A slides up the wall past B.
        assert_eq!(r[0].1[1].stopped_by, vec![]);
        assert_eq!((r[0].1[1].distance, r[0].1[1].energy_spent), (1.0, 0.01));
        assert_eq!(r[0].0.pos, Vec2::new(512.0, 299.0));
        assert_eq!(r[0].0.speed, 1.0);
        assert_eq!(r[1].0.pos, Vec2::new(496.0, 300.0));
        check_bystander(&r[2], 2);
    }

    /// O1 also covers the stationary and head-on cases: a unit driving into
    /// a stationary one stops and the stationary one is untouched; in a
    /// head-on contact both stop.
    #[test]
    fn o1_stationary_and_head_on_cases() {
        let mut b = vec![
            free(500.0, 500.0, 0.0, 1.5, 8.0),
            free(517.0, 500.0, 0.0, 0.0, 8.0),
        ];
        let out = resolve_movement(&field(), &mut b, &[go(1.5), None]);
        assert_eq!(out[0].stopped_by, vec![Stop::Body(1)]);
        assert_eq!((out[1].stopped_by.clone(), out[1].distance), (vec![], 0.0));
        let mut b = vec![
            free(500.0, 500.0, 0.0, 1.5, 8.0),
            free(517.0, 500.0, PI, 1.5, 8.0),
        ];
        let out = resolve_movement(&field(), &mut b, &[go(1.5), go(1.5)]);
        assert_eq!(out[0].stopped_by, vec![Stop::Body(1)]);
        assert_eq!(out[1].stopped_by, vec![Stop::Body(0)]);
    }

    /// M6: a command with a NaN or infinite figure becomes zero speed and
    /// zero turn, flagged as a controller fault, and the state stays finite.
    #[test]
    fn m6_non_finite_commands_become_a_stop_and_a_fault() {
        for bad in [
            MoveCommand {
                target_speed: f64::NAN,
                turn: 0.0,
            },
            MoveCommand {
                target_speed: 1.0,
                turn: f64::INFINITY,
            },
        ] {
            let mut b = vec![free(500.0, 500.0, 0.5, 2.0, 8.0)];
            let out = resolve_movement(&field(), &mut b, &[Some(bad)]);
            assert!(out[0].command_fault);
            assert_eq!(b[0].heading, 0.5);
            // Target zero: braking by the full acceleration (4) from 2.
            assert_eq!(b[0].speed, 0.0);
            assert!(b[0].pos.x.is_finite() && b[0].pos.y.is_finite());
        }
        let mut b = vec![free(500.0, 500.0, 0.0, 1.0, 8.0)];
        let out = resolve_movement(&field(), &mut b, &[go(1.0)]);
        assert!(!out[0].command_fault);
    }

    /// The tangent tolerance does not let a unit creep into a wall it drives
    /// along: 6000 ticks up the face of a wall at heading π/2.
    #[test]
    fn driving_along_a_wall_for_a_whole_segment_does_not_sink_in() {
        let wall = wall_at_520();
        let env = Surroundings {
            obstacles: vec![&wall],
            ..field()
        };
        let mut b = vec![free(512.0, 890.0, PI / 2.0, 0.1, 8.0)];
        b[0].mobility.energy_per_metre = 0.0;
        for _ in 0..6000 {
            let out = resolve_movement(&env, &mut b, &[go(0.1)]);
            assert!(!out[0].stopped());
        }
        assert!(b[0].pos.x <= 512.0 + 1e-8, "{}", b[0].pos.x);
        assert!((b[0].pos.y - 290.0).abs() < 1e-6);
    }
}

/// Checkpoint 3 review findings N1 and N2.
#[cfg(test)]
mod cp3_tests {
    use super::*;
    use crate::unit::Rules;
    use std::sync::mpsc;
    use std::time::Duration;

    fn free(x: f64, y: f64, heading: f64, speed: f64, radius: f64) -> Body {
        Body {
            pos: Vec2::new(x, y),
            heading,
            speed,
            energy: 1e9,
            radius,
            mobility: Mobility {
                top_speed: 4.0,
                acceleration: 4.0,
                reverse_speed: 2.0,
                turn_rate: PI,
                energy_per_metre: 0.01,
            },
            velocity: Vec2::default(),
        }
    }

    fn field() -> Surroundings<'static> {
        Surroundings {
            width: 1400.0,
            height: 900.0,
            ..Default::default()
        }
    }

    fn go(speed: f64) -> Option<MoveCommand> {
        Some(MoveCommand {
            target_speed: speed,
            turn: 0.0,
        })
    }

    /// Runs the solver on another thread and fails if it does not return.
    fn resolve_within(
        bodies: Vec<Body>,
        cmds: Vec<Option<MoveCommand>>,
    ) -> (Vec<MoveOutcome>, Vec<Body>) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut b = bodies;
            let out = resolve_movement(&field(), &mut b, &cmds);
            let _ = tx.send((out, b));
        });
        rx.recv_timeout(Duration::from_secs(5))
            .expect("the solver did not terminate")
    }
    /// N1: Astra's touching pair whose closing speed rounded just above
    /// TANGENT_EPSILON while each unit's own approach rounded just below
    /// half of it, so the contact was kept and nobody stopped, for ever.
    /// Now one pair of numbers decides both: the solver ends, both body
    /// orders agree, and the units do not overlap.
    #[test]
    fn n1_a_barely_closing_contact_cannot_loop_the_solver() {
        let speed = 1.64849549757066;
        let a = free(500.0, 500.0, 0.643501108792981, speed, 3.0);
        let b = free(509.0, 512.0, 0.6435011087935876, speed, 12.0);
        let run = |order: [usize; 2]| {
            let all = [a.clone(), b.clone()];
            let bodies: Vec<Body> = order.iter().map(|&i| all[i].clone()).collect();
            let (out, end) = resolve_within(bodies, vec![go(speed), go(speed)]);
            // Back to the original order, body stops renamed.
            let mut res = vec![None, None];
            for (k, &i) in order.iter().enumerate() {
                let mut o = out[k].clone();
                for s in o.stopped_by.iter_mut() {
                    if let Stop::Body(j) = *s {
                        *s = Stop::Body(order[j]);
                    }
                }
                res[i] = Some((o, end[k].clone()));
            }
            res.into_iter().map(Option::unwrap).collect::<Vec<_>>()
        };
        let first = run([0, 1]);
        assert_eq!(run([1, 0]), first);
        let gap = first[0].1.pos.dist(first[1].1.pos);
        assert!(gap >= 15.0 - CONTACT_EPSILON, "{gap}");
    }
    /// N2: the M2 example at 1/64 m/tick. Alone, the Trooper reaches the
    /// edge exactly at the end of the tick and stops; an unrelated
    /// collision a third of the way through must not change that.
    #[test]
    fn n2_a_slow_end_of_tick_stop_survives_an_unrelated_collision() {
        let t = Rules::ref8().build_trooper();
        assert_eq!(t.radius, 8.0);
        let slow = 0.015625;
        let a = free(1391.984375, 300.0, 0.0, slow, t.radius);
        let mut alone = vec![a.clone()];
        let out_alone = resolve_movement(&field(), &mut alone, &[go(slow)]);
        assert_eq!(out_alone[0].stopped_by, vec![Stop::Edge]);
        assert_eq!(alone[0].speed, 0.0);
        let mut three = vec![
            a,
            free(500.0, 500.0, 0.0, 1.5, t.radius),
            free(517.0, 500.0, PI, 1.5, t.radius),
        ];
        let out = resolve_movement(&field(), &mut three, &[go(slow), go(1.5), go(1.5)]);
        assert_eq!(out[0], out_alone[0]);
        assert_eq!(three[0], alone[0]);
    }
}
