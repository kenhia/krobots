//! Headless segments (ruleset §10.3: "Runs headless, far faster than real
//! time"), and the drive-and-look team the sprint 001 replay tests play.
//!
//! [`Wanderer`] is not a team anyone should field. Its units drive, look
//! and shoot: each patrols a ring of waypoints, heads for an enemy gate once
//! the team has found one, backs out and turns when it is stuck, and asks
//! every beam emitter to fire at the nearest enemy it sees this tick within
//! that beam's range (refusals cost nothing, so it does not track
//! cooldowns). It exists so a whole segment exercises deployment, movement,
//! collisions, sensing, the team picture, beams and the life cycle. It also drives the XS scouts, which is test
//! behaviour only: the scout's fixed controller arrives in sprint 003. Real
//! teams belong in `krobots-teams`.
//!
//! [`report`] is the result record ruleset §10.3 asks for. Every result says
//! `compute: unmetered` (ref-8 §6, the pre-league exception).
//!
//! [`demo_hits`] is a fixed script of hits that exercises the unit life
//! cycle (stun, grace, reboot, disable) in a whole segment until the test
//! team can fight; `krobots-run --scripted-hits` plays it.

use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::field::Field;
use krobots_sim::geom::Vec2;
use krobots_sim::movement::{wrap_heading, MoveCommand};
use krobots_sim::roster::Roster;
use krobots_sim::segment::{
    Aim, Controller, FireRequest, ScriptedHit, Segment, SetupError, TeamEntry, TeamProgram, View,
    Weapon,
};
use krobots_sim::sensing::UnitState;
use krobots_sim::unit::{Emitter, Rules, UnitSpec};
use krobots_sim::RULES_VERSION;

/// The build this binary was compiled from (see `build.rs`).
pub const BUILD: &str = env!("KROBOTS_BUILD");

/// The drive-look-and-shoot team program.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wanderer {
    /// Never fire: the scripted life-cycle demonstration holds fire so its
    /// script is the only source of hits.
    pub holds_fire: bool,
}

impl TeamProgram for Wanderer {
    fn name(&self) -> &str {
        "wanderer"
    }

    fn version(&self) -> &str {
        "2"
    }

    fn controller(&self, roster_index: usize, _: &UnitSpec) -> Box<dyn Controller> {
        Box::new(WandererUnit {
            holds_fire: self.holds_fire,
            next: roster_index % WAYPOINTS.len(),
            stuck: 0,
            escape: 0,
        })
    }
}

/// Waypoints as fractions of the field's width and height.
const WAYPOINTS: [(f64, f64); 6] = [
    (0.25, 0.2),
    (0.5, 0.15),
    (0.8, 0.25),
    (0.75, 0.8),
    (0.5, 0.85),
    (0.2, 0.75),
];

/// Within this distance of a waypoint, a unit moves on to the next.
const ARRIVED: f64 = 40.0;
/// Ticks at near-zero speed before a unit decides it is stuck.
const STUCK_TICKS: u32 = 8;
/// Ticks it then spends backing and turning.
const ESCAPE_TICKS: u32 = 12;

struct WandererUnit {
    holds_fire: bool,
    next: usize,
    stuck: u32,
    escape: u32,
}

impl Controller for WandererUnit {
    fn replay_state(&self) -> Vec<u64> {
        vec![
            u64::from(self.holds_fire),
            self.next as u64,
            u64::from(self.stuck),
            u64::from(self.escape),
        ]
    }

    fn command(&mut self, view: &View) -> MoveCommand {
        let me = view.me;
        let spec = view.spec;
        if self.escape > 0 {
            self.escape -= 1;
            let side = if me.roster_index.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: side * spec.turn_rate,
            };
        }
        if me.speed.abs() < 0.05 && !me.protected {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        if self.stuck >= STUCK_TICKS {
            self.stuck = 0;
            self.escape = ESCAPE_TICKS;
            self.next = (self.next + 1) % WAYPOINTS.len();
        }
        let arena = view.arena;
        let waypoint = |i: usize| {
            let (fx, fy) = WAYPOINTS[i];
            Vec2::new(fx * arena.width, fy * arena.height)
        };
        let mut target = waypoint(self.next);
        if me.pos.dist(target) < ARRIVED {
            self.next = (self.next + 1) % WAYPOINTS.len();
            target = waypoint(self.next);
        }
        if let Some(g) = view.picture.gates.first() {
            if !me.roster_index.is_multiple_of(2) {
                target = g.area.centre();
            }
        }
        let d = target - me.pos;
        // Forward is (cos θ, −sin θ): y grows down the screen.
        let want = (-d.y).atan2(d.x);
        let turn = wrap_heading(want - me.heading);
        let speed = if turn.abs() > 1.0 {
            0.3 * spec.top_speed
        } else {
            spec.top_speed
        };
        MoveCommand {
            target_speed: speed,
            turn,
        }
    }

    fn fire(&mut self, view: &View) -> Vec<FireRequest> {
        if self.holds_fire {
            return Vec::new();
        }
        let me = view.me.pos;
        let seen: Vec<Vec2> = view
            .picture
            .contacts
            .iter()
            .filter(|o| o.tick == view.tick)
            .filter(|o| !matches!(o.state, UnitState::Disabled))
            .map(|o| o.pos)
            .collect();
        view.spec
            .emitters
            .iter()
            .enumerate()
            .filter_map(|(n, e)| match e {
                Emitter::Beam(_, b) => seen
                    .iter()
                    .filter(|p| me.dist(**p) <= b.range)
                    .min_by(|a, c| me.dist(**a).total_cmp(&me.dist(**c)))
                    .map(|p| FireRequest {
                        emitter: n,
                        aim: Aim::Heading((-(p.y - me.y)).atan2(p.x - me.x)),
                    }),
                // A lob at the nearest enemy seen this tick that is
                // comfortably inside its range, so this tick's movement
                // does not carry it out (ref-8 §4.6).
                Emitter::Lob(_, l) => seen
                    .iter()
                    .filter(|p| {
                        let d = me.dist(**p);
                        d >= l.min_range + LOB_MARGIN && d <= l.max_range - LOB_MARGIN
                    })
                    .min_by(|a, c| me.dist(**a).total_cmp(&me.dist(**c)))
                    .map(|p| FireRequest {
                        emitter: n,
                        aim: Aim::Point(*p),
                    }),
            })
            .collect()
    }
}

/// How far inside a lob's range limits the test team keeps its aim, m.
const LOB_MARGIN: f64 = 5.0;

/// One headless segment's setup.
#[derive(Clone, Debug)]
pub struct Match {
    /// Competition seed.
    pub seed: u64,
    /// `(entrant identity, gate number, roster)` per team.
    pub teams: Vec<(u64, u32, Roster)>,
    /// Scripted hits (see [`ScriptedHit`]); empty for an ordinary segment.
    pub hits: Vec<ScriptedHit>,
    /// Every team holds fire (the scripted demonstration does).
    pub hold_fire: bool,
}

/// The scripted life-cycle demonstration for Balanced at gate 1 against
/// Scout net at gate 2 (every unit is out of protection by tick 106):
///
/// - gate 1's Heavy (roster 10, 9 IP) is stunned on tick 200, hit in grace
///   on 230 (nothing happens) and finished on 260, the first tick after
///   grace;
/// - gate 2's unit 12 (a minimum armed unit) is stunned on 300, reboots on
///   450 and, with no reboot left, is disabled straight from active on 500;
/// - gate 1's Trooper (roster 4) loses one IP on 300;
/// - on tick 1000 both teams lose a unit at once (gate 1's skirmisher 5,
///   gate 2's scout 0); both reboot on 1150; the skirmisher is disabled from
///   active on 1200.
///
/// The script names roster positions, so it only means anything for
/// [`DEMO_ROSTERS`]; [`demo_hits_for`] refuses any other pairing.
pub fn demo_hits() -> Vec<ScriptedHit> {
    let hit = |tick, gate, roster_index, power| ScriptedHit {
        tick,
        gate,
        roster_index,
        power,
    };
    vec![
        hit(200, 1, 10, 99),
        hit(230, 1, 10, 1),
        hit(260, 1, 10, 1),
        hit(300, 2, 12, 99),
        hit(500, 2, 12, 99),
        hit(300, 1, 4, 1),
        hit(1000, 1, 5, 99),
        hit(1000, 2, 0, 99),
        hit(1200, 1, 5, 99),
    ]
}

/// The reference rosters [`demo_hits`] is written for: gate 1, gate 2.
pub const DEMO_ROSTERS: (&str, &str) = ("Balanced", "Scout net");

/// [`demo_hits`], if gate 1 and gate 2 hold [`DEMO_ROSTERS`]; otherwise an
/// explanation (the engine's [`Segment::script_hits`] still takes any
/// script for any roster).
pub fn demo_hits_for(gate1: &str, gate2: &str) -> Result<Vec<ScriptedHit>, String> {
    let (want1, want2) = DEMO_ROSTERS;
    if (gate1, gate2) == DEMO_ROSTERS {
        Ok(demo_hits())
    } else {
        Err(format!(
            "--scripted-hits plays a script written for {want1} at gate 1 and {want2} at \
             gate 2 (it names their roster positions); got {gate1} and {gate2}"
        ))
    }
}

/// How a run is played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shuffle {
    /// List the teams in reverse order.
    pub reverse_teams: bool,
    /// Reorder the engine's units by this key before every tick.
    pub unit_key: Option<u64>,
    /// Reverse the field's gate array (same gates, same numbers).
    pub reverse_gates: bool,
    /// Reverse the field's obstacle array (same obstacles, same numbers).
    pub reverse_obstacles: bool,
}

/// Sets a Crossroads segment up with every team playing [`Wanderer`].
pub fn setup(m: &Match, shuffle: Shuffle) -> Result<Segment, SetupError> {
    let mut entries: Vec<TeamEntry> = m
        .teams
        .iter()
        .map(|(entrant, gate, roster)| TeamEntry {
            entrant: *entrant,
            gate: *gate,
            roster: roster.clone(),
            program: Box::new(Wanderer {
                holds_fire: m.hold_fire,
            }),
        })
        .collect();
    if shuffle.reverse_teams {
        entries.reverse();
    }
    let mut field = Field::crossroads();
    if shuffle.reverse_gates {
        field.gates.reverse();
    }
    if shuffle.reverse_obstacles {
        field.obstacles.reverse();
    }
    let mut s = Segment::new(Rules::ref8(), field, entries, m.seed)?;
    s.script_hits(m.hits.iter().copied());
    Ok(s)
}

/// Plays a segment to the end.
pub fn play(m: &Match, shuffle: Shuffle) -> Result<Segment, SetupError> {
    let mut s = setup(m, shuffle)?;
    while !s.finished() {
        if let Some(key) = shuffle.unit_key {
            s.permute_units(key ^ u64::from(s.tick()));
        }
        s.step();
    }
    Ok(s)
}

/// The result record for a played segment (ruleset §10.3): build, rules
/// and configuration versions, field, seeds, the compute label, each
/// team's entrant, roster and program, and the final-state hash.
pub fn report(m: &Match, shuffle: Shuffle, s: &Segment) -> String {
    let mut out = String::new();
    let mut line = |l: String| {
        out.push_str(&l);
        out.push('\n');
    };
    line(format!("build: {BUILD}"));
    line(format!(
        "rules: {RULES_VERSION}, configuration: {CONFIG_VERSION}"
    ));
    line("compute: unmetered".to_string());
    line("field: Crossroads".to_string());
    line(format!("competition seed: {}", m.seed));
    line(format!("segment seed: {:#018x}", s.seed()));
    line(format!("shuffle: {shuffle:?}"));
    line(format!(
        "scripted hits: {}{}",
        m.hits.len(),
        if m.hold_fire { ", fire held" } else { "" }
    ));
    for t in s.teams() {
        line(format!(
            "gate {}: entrant {}, roster {:?} ({} units, {} deployed), program {} v{}; picture: {} contacts, {} blocks, {} gates, {} pads, {} firing reveals, {} hit reports",
            t.gate, t.entrant, t.roster, t.roster_units, t.deployed, t.program, t.version,
            t.contacts, t.blocks, t.gates, t.pads, t.reveals, t.hit_reports
        ));
    }
    let units = s.units();
    let count =
        |f: fn(&krobots_sim::life::Life) -> bool| units.iter().filter(|u| f(&u.life)).count();
    line(format!(
        "life: {} active, {} stunned, {} disabled; {} life events",
        count(|l| matches!(l, krobots_sim::life::Life::Active)),
        count(|l| matches!(l, krobots_sim::life::Life::Stunned { .. })),
        count(|l| matches!(l, krobots_sim::life::Life::Disabled { .. })),
        s.events().len()
    ));
    let fouls = s
        .shots()
        .iter()
        .filter(|x| matches!(x.outcome, krobots_sim::segment::BeamOutcome::Foul { .. }))
        .count();
    let hits = |w: Weapon| s.hits().iter().filter(move |h| h.weapon == w);
    line(format!(
        "beams: {} fired, {} hits ({} valid), {fouls} fouls",
        s.shots().len(),
        hits(Weapon::Beam).count(),
        hits(Weapon::Beam).filter(|h| h.valid).count()
    ));
    line(format!(
        "lobs: {} launched, {} in flight, {} hits ({} valid)",
        s.lobs().len(),
        s.in_flight().len(),
        hits(Weapon::Lob).count(),
        hits(Weapon::Lob).filter(|h| h.valid).count()
    ));
    let faults: u64 = units.iter().map(|u| u.command_faults).sum();
    line(format!("ticks: {}, controller faults: {faults}", s.tick()));
    line(format!("final state hash: {:#018x}", s.state_hash()));
    out
}
