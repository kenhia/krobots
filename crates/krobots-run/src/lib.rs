//! Headless segments (ruleset §10.3: "Runs headless, far faster than real
//! time"), and the drive-and-look team the sprint 001 replay tests play.
//!
//! [`Wanderer`] is not a team anyone should field. Its units only drive and
//! look: each patrols a ring of waypoints, heads for an enemy gate once the
//! team has found one, and backs out and turns when it is stuck. It exists
//! so a whole segment exercises deployment, movement, collisions, sensing
//! and the team picture. It also drives the XS scouts, which is test
//! behaviour only: the scout's fixed controller arrives in sprint 003. Real
//! teams belong in `krobots-teams`.
//!
//! [`report`] is the result record ruleset §10.3 asks for. Every result says
//! `compute: unmetered` (ref-7 §6, the pre-league exception).

use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::field::Field;
use krobots_sim::geom::Vec2;
use krobots_sim::movement::{wrap_heading, MoveCommand};
use krobots_sim::roster::Roster;
use krobots_sim::segment::{Controller, Segment, SetupError, TeamEntry, TeamProgram, View};
use krobots_sim::unit::{Rules, UnitSpec};
use krobots_sim::RULES_VERSION;

/// The build this binary was compiled from (see `build.rs`).
pub const BUILD: &str = env!("KROBOTS_BUILD");

/// The drive-and-look team program.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wanderer;

impl TeamProgram for Wanderer {
    fn name(&self) -> &str {
        "wanderer"
    }

    fn version(&self) -> &str {
        "1"
    }

    fn controller(&self, roster_index: usize, _: &UnitSpec) -> Box<dyn Controller> {
        Box::new(WandererUnit {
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
    next: usize,
    stuck: u32,
    escape: u32,
}

impl Controller for WandererUnit {
    fn replay_state(&self) -> Vec<u64> {
        vec![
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
}

/// One headless segment's setup.
#[derive(Clone, Debug)]
pub struct Match {
    /// Competition seed.
    pub seed: u64,
    /// `(entrant identity, gate number, roster)` per team.
    pub teams: Vec<(u64, u32, Roster)>,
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
            program: Box::new(Wanderer),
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
    Segment::new(Rules::ref6(), field, entries, m.seed)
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
    for t in s.teams() {
        line(format!(
            "gate {}: entrant {}, roster {:?} ({} units, {} deployed), program {} v{}; picture: {} contacts, {} blocks, {} gates, {} pads",
            t.gate, t.entrant, t.roster, t.roster_units, t.deployed, t.program, t.version,
            t.contacts, t.blocks, t.gates, t.pads
        ));
    }
    let faults: u32 = s.units().iter().map(|u| u.command_faults).sum();
    line(format!("ticks: {}, controller faults: {faults}", s.tick()));
    line(format!("final state hash: {:#018x}", s.state_hash()));
    out
}
