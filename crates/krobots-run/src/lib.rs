//! Headless segments (ruleset §10.3: "Runs headless, far faster than real
//! time"), and the drive-and-look team the sprint 001 replay tests play.
//!
//! [`Wanderer`] is not a team anyone should field. Its units only drive and
//! look: each patrols a ring of waypoints, heads for an enemy gate once the
//! team has found one, and backs out and turns when it is stuck. It exists
//! so a whole segment exercises deployment, movement, collisions, sensing
//! and the team picture. Real teams belong in `krobots-teams`.

use krobots_sim::field::Field;
use krobots_sim::geom::Vec2;
use krobots_sim::movement::{wrap_heading, MoveCommand};
use krobots_sim::roster::Roster;
use krobots_sim::segment::{Controller, Segment, SetupError, TeamEntry, TeamProgram, View};
use krobots_sim::unit::{Rules, UnitSpec};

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
        if let Some(g) = view.picture.gates().first() {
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
    /// `(gate number, roster)` per team.
    pub teams: Vec<(u32, Roster)>,
}

/// How a run is played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shuffle {
    /// List the teams in reverse order.
    pub reverse_teams: bool,
    /// Reorder the engine's units by this key before every tick.
    pub unit_key: Option<u64>,
}

/// Sets a Crossroads segment up with every team playing [`Wanderer`].
pub fn setup(m: &Match, shuffle: Shuffle) -> Result<Segment, SetupError> {
    let mut entries: Vec<TeamEntry> = m
        .teams
        .iter()
        .map(|(gate, roster)| TeamEntry {
            gate: *gate,
            roster: roster.clone(),
            program: Box::new(Wanderer),
        })
        .collect();
    if shuffle.reverse_teams {
        entries.reverse();
    }
    Segment::new(Rules::ref6(), Field::crossroads(), entries, m.seed)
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
