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
//! [`Hunter`] is the second test team that fights (WI 5553), with a
//! different policy: it moves as a pack toward the best evidence of an
//! enemy it has (a current contact, then a fresh firing reveal, then the
//! latest arena broadcast, then a known enemy gate), stops to fight inside
//! beam range, holds a beam whose line passes a teammate, prefers active
//! targets to stunned ones, and lobs at reveals it cannot see. It is a test
//! harness, not a league team.
//!
//! [`report`] is the result record ruleset §10.3 asks for: the score, how
//! the segment ended and the tallies. Every result says `compute:
//! unmetered` (ref-9 §6, the pre-league exception); a segment with scripted
//! hits also says `score: unscored` (S12).
//!
//! [`demo_hits`] is a fixed script of hits that exercises the unit life
//! cycle (stun, grace, reboot, disable) in a whole segment until the test
//! team can fight; `krobots-run --scripted-hits` plays it.

use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::field::Field;
use krobots_sim::geom::Vec2;
use krobots_sim::metrics::BeamTally;
use krobots_sim::movement::{wrap_heading, MoveCommand};
use krobots_sim::roster::Roster;
use krobots_sim::scoring::{show, zero, Credit, Share, TeamScore};
use krobots_sim::segment::{
    Aim, Controller, FireRequest, FriendStatus, ScriptedHit, Segment, SetupError, TeamEntry,
    TeamProgram, View, Weapon,
};
use krobots_sim::sensing::{Observation, TeamLabel, UnitState};
use krobots_sim::unit::{Emitter, Rules, UnitKind, UnitSpec};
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

/// The pack-hunting test team (see the crate documentation).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hunter;

impl TeamProgram for Hunter {
    fn name(&self) -> &str {
        "hunter"
    }

    fn version(&self) -> &str {
        "1"
    }

    fn controller(&self, _: usize, _: &UnitSpec) -> Box<dyn Controller> {
        Box::new(HunterUnit {
            stuck: 0,
            escape: 0,
        })
    }
}

/// A firing reveal older than this many ticks is no longer chased.
const REVEAL_MEMORY: u32 = 120;
/// Within this fraction of its longest beam's range a Hunter stops to fight.
const FIGHT_FRACTION: f64 = 0.7;
/// A beam is held when a teammate's centre is this close to its line, m.
const LINE_CLEARANCE: f64 = 12.0;

struct HunterUnit {
    stuck: u32,
    escape: u32,
}

/// Contacts seen this tick that are not disabled, active ones first, each
/// group nearest first.
fn targets<'a>(view: &'a View, from: Vec2) -> Vec<&'a Observation> {
    let mut v: Vec<&Observation> = view
        .picture
        .contacts
        .iter()
        .filter(|o| o.tick == view.tick && !matches!(o.state, UnitState::Disabled))
        .collect();
    v.sort_by(|a, b| {
        let stunned = |o: &Observation| matches!(o.state, UnitState::Stunned);
        stunned(a)
            .cmp(&stunned(b))
            .then(from.dist(a.pos).total_cmp(&from.dist(b.pos)))
            .then(a.contact.0.cmp(&b.contact.0))
    });
    v
}

/// Where the pack is going: the best evidence of an enemy it holds.
fn quarry(view: &View) -> Vec2 {
    let me = view.me.pos;
    if let Some(o) = targets(view, me).first() {
        return o.pos;
    }
    if let Some(r) = view
        .picture
        .reveals
        .iter()
        .rfind(|r| view.tick.saturating_sub(r.tick) <= REVEAL_MEMORY)
    {
        return r.pos;
    }
    let arena = view.arena;
    if let Some(b) = view.picture.broadcasts.last() {
        let centre = |row: u8, column: u8| {
            Vec2::new(
                (f64::from(column) + 0.5) * arena.width / 4.0,
                (f64::from(row) + 0.5) * arena.height / 4.0,
            )
        };
        if let Some(c) = b
            .teams
            .iter()
            .filter(|(label, _)| *label != TeamLabel(0))
            .flat_map(|(_, cells)| cells.iter())
            .map(|c| centre(c.row, c.column))
            .min_by(|a, c| me.dist(*a).total_cmp(&me.dist(*c)))
        {
            return c;
        }
    }
    if let Some(g) = view.picture.gates.first() {
        return g.area.centre();
    }
    Vec2::new(arena.width / 2.0, arena.height / 2.0)
}

impl Controller for HunterUnit {
    fn replay_state(&self) -> Vec<u64> {
        vec![u64::from(self.stuck), u64::from(self.escape)]
    }

    fn command(&mut self, view: &View) -> MoveCommand {
        let me = view.me;
        let spec = view.spec;
        if self.escape > 0 {
            self.escape -= 1;
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: -spec.turn_rate,
            };
        }
        let target = quarry(view);
        let reach = spec
            .emitters
            .iter()
            .map(|e| match e {
                Emitter::Beam(_, b) => b.range,
                Emitter::Lob(_, l) => l.max_range,
            })
            .fold(0.0, f64::max);
        let fighting = !targets(view, me.pos).is_empty()
            && me.pos.dist(target) <= FIGHT_FRACTION * reach.max(1.0);
        if !fighting && me.speed.abs() < 0.05 && !me.protected {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        if self.stuck >= STUCK_TICKS {
            self.stuck = 0;
            self.escape = ESCAPE_TICKS;
        }
        let d = target - me.pos;
        let want = (-d.y).atan2(d.x);
        let turn = wrap_heading(want - me.heading);
        let speed = if fighting {
            0.0
        } else if turn.abs() > 1.0 {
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
        let me = view.me.pos;
        let mates: Vec<Vec2> = view
            .team
            .iter()
            .filter(|r| r.roster_index != view.me.roster_index)
            .filter_map(|r| match r.status {
                FriendStatus::Active { pos, .. } => Some(pos),
                _ => None,
            })
            .collect();
        // A teammate near the line and nearer than the target.
        let blocked = |to: Vec2| {
            let line = to - me;
            let len = line.len();
            mates.iter().any(|&m| {
                let along = (m - me).dot(line) / len.max(1e-9);
                along > 0.0
                    && along < len
                    && ((m - me).len().powi(2) - along * along).max(0.0).sqrt() < LINE_CLEARANCE
            })
        };
        let seen = targets(view, me);
        let fresh_reveal = view
            .picture
            .reveals
            .iter()
            .rfind(|r| r.tick + 1 >= view.tick)
            .map(|r| r.pos);
        view.spec
            .emitters
            .iter()
            .enumerate()
            .filter_map(|(n, e)| match e {
                Emitter::Beam(_, b) => seen
                    .iter()
                    .find(|o| me.dist(o.pos) <= b.range && !blocked(o.pos))
                    .map(|o| FireRequest {
                        emitter: n,
                        aim: Aim::Heading((-(o.pos.y - me.y)).atan2(o.pos.x - me.x)),
                    }),
                Emitter::Lob(_, l) => {
                    let ok = |p: Vec2| {
                        let d = me.dist(p);
                        d >= l.min_range + LOB_MARGIN && d <= l.max_range - LOB_MARGIN
                    };
                    // Lead a seen target by its velocity over the flight;
                    // otherwise lob at a fresh reveal, unseen.
                    let led = seen
                        .iter()
                        .map(|o| o.pos + o.velocity * f64::from(l.flight))
                        .find(|p| ok(*p));
                    led.or(fresh_reveal.filter(|p| ok(*p)))
                        .map(|p| FireRequest {
                            emitter: n,
                            aim: Aim::Point(p),
                        })
                }
            })
            .collect()
    }
}

/// A test team program, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    /// [`Wanderer`].
    Wanderer,
    /// [`Hunter`].
    Hunter,
}

impl Program {
    /// By its name, `wanderer` or `hunter`.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "wanderer" => Some(Program::Wanderer),
            "hunter" => Some(Program::Hunter),
            _ => None,
        }
    }

    fn build(self, holds_fire: bool) -> Box<dyn TeamProgram> {
        match self {
            Program::Wanderer => Box::new(Wanderer { holds_fire }),
            Program::Hunter => Box::new(Hunter),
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
    /// Scripted hits (see [`ScriptedHit`]); empty for an ordinary segment.
    pub hits: Vec<ScriptedHit>,
    /// Every team holds fire (the scripted demonstration does; it plays
    /// every team as a [`Wanderer`]).
    pub hold_fire: bool,
    /// Each team's program, in the order of `teams`; a team without one
    /// plays [`Wanderer`].
    pub programs: Vec<Program>,
    /// A shorter segment than the configuration's, for fixtures (see
    /// [`check_ticks`]). Recorded in the result as an override.
    pub ticks: Option<u32>,
}

/// Whether `n` is an allowed `--ticks`: the override exists for shorter
/// fixtures, so it must be positive (ruleset v10 §10.3 [council]: "A
/// segment must have a positive configured tick limit") and no longer than
/// the reference configuration's segment.
pub fn check_ticks(n: u32) -> Result<(), String> {
    let max = Rules::ref9().params.segment_ticks;
    if n == 0 || n > max {
        return Err(format!(
            "--ticks: {n} is outside 1 to {max} (the override is for shorter fixtures)"
        ));
    }
    Ok(())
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

/// Sets a Crossroads segment up, each team playing its program.
pub fn setup(m: &Match, shuffle: Shuffle) -> Result<Segment, SetupError> {
    let mut entries: Vec<TeamEntry> = m
        .teams
        .iter()
        .enumerate()
        .map(|(n, (entrant, gate, roster))| {
            let program = if m.hold_fire {
                Program::Wanderer
            } else {
                m.programs.get(n).copied().unwrap_or(Program::Wanderer)
            };
            TeamEntry {
                entrant: *entrant,
                gate: *gate,
                roster: roster.clone(),
                program: program.build(m.hold_fire),
            }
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
    let mut rules = Rules::ref9();
    if let Some(n) = m.ticks {
        rules.params.segment_ticks = n;
    }
    let mut s = Segment::new(rules, field, entries, m.seed)?;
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

/// Each team summary, by gate, with its entry in the match.
fn sorted_teams<'a>(
    m: &'a Match,
    s: &Segment,
) -> Vec<(krobots_sim::segment::TeamSummary, &'a (u64, u32, Roster))> {
    s.teams()
        .into_iter()
        .filter_map(|t| m.teams.iter().find(|x| x.1 == t.gate).map(|x| (t, x)))
        .collect()
}

/// Whether the survivor at `gate` loses on points, and whether it ties for
/// the highest score; never both (ruleset v10 §9.5 [council]).
pub fn survivor_standing(scores: &[TeamScore], gate: u32) -> (bool, bool) {
    let Some(mine) = scores.iter().find(|x| x.gate == gate).map(|x| x.raw()) else {
        return (false, false);
    };
    let others = || scores.iter().filter(|x| x.gate != gate).map(|x| x.raw());
    let beaten = others().any(|r| r > mine);
    let tied = !beaten && others().any(|r| r == mine);
    (beaten, tied)
}

/// The result record for a played segment (ruleset §10.3, S20): build,
/// rules and configuration versions, field, seeds, the compute label, each
/// team's entrant, roster, prices and program, how the segment ended, the
/// score, the tallies and metrics, and the final-state hash.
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
    // Ruleset v10 §10.3 [council]: "Record the configured segment tick
    // limit separately from the number of ticks actually played. Record any
    // override of a named configuration needed to reproduce the segment."
    let named = Rules::ref9().params.segment_ticks;
    line(format!(
        "segment tick limit: {}{}",
        s.tick_limit(),
        if s.tick_limit() == named {
            format!(" ({CONFIG_VERSION})")
        } else {
            format!(" (override of {CONFIG_VERSION}'s {named})")
        }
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
    line(format!(
        "score: {}",
        if s.scored() {
            "official"
        } else {
            "unscored (scripted hits: a non-competitive simulation)"
        }
    ));
    let budget = Rules::ref9().params.team_budget;
    for (t, (_, _, roster)) in sorted_teams(m, s) {
        line(format!(
            "gate {}: entrant {}, roster {:?} ({} units, {} deployed), program {} v{}; picture: {} contacts, {} blocks, {} gates, {} pads, {} firing reveals, {} hit reports, {} broadcasts",
            t.gate, t.entrant, t.roster, t.roster_units, t.deployed, t.program, t.version,
            t.contacts, t.blocks, t.gates, t.pads, t.reveals, t.hit_reports, t.broadcasts
        ));
        let built = Rules::ref9().build_roster(roster);
        if let Ok(built) = built {
            let total: u32 = built.units.iter().map(|u| u.price).sum();
            let standard: u32 = built
                .units
                .iter()
                .filter(|u| matches!(u.kind, UnitKind::Scout | UnitKind::Trooper))
                .map(|u| u.price)
                .sum();
            let designs: Vec<String> = built
                .units
                .iter()
                .map(|u| format!("{} {}", u.name, u.price))
                .collect();
            line(format!(
                "  roster: {}; spent {total} of {budget} (unused {}), standard units {standard}",
                designs.join(", "),
                budget.saturating_sub(total)
            ));
        }
    }
    match s.ending() {
        Some(e) => line(format!(
            "ending: {:?} after tick {} ({} ticks played); firing closed: {}; contenders: {:?}; bonus: {}",
            e.reason,
            e.last_tick,
            s.tick(),
            s.firing_closed().map_or("no".to_string(), |t| format!("tick {t}")),
            e.contenders,
            e.bonus
                .as_ref()
                .map_or("none".to_string(), |(g, c)| format!("gate {g}, {}", show(c, 3)))
        )),
        None => line(format!("ending: not ended ({} ticks played)", s.tick())),
    }
    for sc in s.scores() {
        let h = |k: Share| show(&sc.hostile[&k], 3);
        line(format!(
            "score gate {}: raw {} = H {} (hit {}, stun {}, finish {}, cumulative {}) - F {} - Q {} + L {}",
            sc.gate,
            show(&sc.raw(), 3),
            show(&sc.gross(), 3),
            h(Share::Hit),
            h(Share::Stun),
            h(Share::Finish),
            h(Share::Cumulative),
            show(&sc.friendly, 3),
            show(&sc.fouls, 3),
            show(&sc.bonus, 3)
        ));
    }
    let metrics = s.metrics();
    let tick = |t: Option<u32>| t.map_or("-".to_string(), |t| t.to_string());
    let span = |t: Option<(u32, u32)>| t.map_or("-".to_string(), |(a, b)| format!("{a}..{b}"));
    for (gate, t) in &metrics.teams {
        let b: &BeamTally = &t.beams;
        let refusals: Vec<String> = t
            .refusals
            .iter()
            .map(|(r, n)| format!("{r:?} {n}"))
            .collect();
        line(format!(
            "tally gate {gate}: {} requests (refused: {}); beams: {} valid, {} grace-invalid, {} missed, {} blocked ({} obstacle, {} friendly, {} tie), {} edge, {} expired; lobs: {} launched, {} landed, {} with a valid hit, {} valid hits, {} invalid; {} hostile tags, {} friendly hits, {} hits received; IP removed {}",
            t.requests,
            if refusals.is_empty() { "none".to_string() } else { refusals.join(", ") },
            b.valid, b.invalid, b.miss, b.blocked(), b.obstacle, b.foul, b.tie, b.edge, b.expired,
            t.lobs_launched, t.lobs_landed, t.lobs_with_valid_hit, t.lob_valid_hits, t.lob_invalid_hits,
            t.hostile_hits, t.friendly_hits, t.hits_received, show(&t.ip_removed, 3)
        ));
        let weapon = |w: Weapon| {
            t.by_weapon.get(&w).map_or("0".to_string(), |c| {
                format!(
                    "{} hostile, {} friendly, {} fouls",
                    show(&c.hostile, 3),
                    show(&c.friendly, 3),
                    show(&c.fouls, 3)
                )
            })
        };
        line(format!(
            "  first contact {}, tags inflicted {}, received {}, eliminated {}; credit by beam: {}; by lob: {}; no current contact at aim: {} lobs ({} stale only, {} with a current contact), {} valid hostile hits, {} hostile credit, {} friendly deductions",
            tick(t.first_contact),
            span(t.tags_inflicted),
            span(t.tags_received),
            tick(t.eliminated_on),
            weapon(Weapon::Beam),
            weapon(Weapon::Lob),
            t.blind.launches,
            t.blind.stale_only,
            t.blind.current,
            t.blind.valid_hostile_hits,
            show(&t.blind.hostile_credit, 3),
            show(&t.blind.friendly_deductions, 3)
        ));
    }
    let (all, resolved) = metrics.reboot_rates();
    let rate = |r: Option<(u64, u64)>| r.map_or("-".to_string(), |(a, b)| format!("{a}/{b}"));
    let scoreless = s.scores().iter().all(|x| x.gross() == Credit::default());
    let all_zero = s.scores().iter().all(|x| x.raw() == Credit::default());
    let last = s.ending().map(|e| e.last_tick);
    line(format!(
        "metrics: first contact {}; last score change {} ({} ticks remaining after it); first elimination {}; stuns {} (reboots/all {}, reboots/resolved {}); scoreless {scoreless}, all raw zero {all_zero}",
        tick(metrics.first_contact),
        tick(metrics.last_score_change),
        match (last, metrics.last_score_change) {
            (Some(l), Some(c)) => (l - c).to_string(),
            _ => "-".to_string(),
        },
        tick(metrics.first_elimination),
        metrics.stuns.len(),
        rate(all),
        rate(resolved)
    ));
    if let Some((gate, _)) = s.ending().and_then(|e| e.bonus.clone()) {
        // Ruleset v10 §9.5 [council]: "record a tie for highest score when
        // no other team has a greater raw score and at least one other team
        // has an equal raw score. A survivor tied with another team below
        // the highest score records a loss."
        let (beaten, tied) = survivor_standing(&s.scores(), gate);
        let before = metrics
            .credit_at_first_elimination
            .get(&gate)
            .map_or("-".to_string(), |(b, on)| {
                format!("{} before, {} on that tick", show(b, 3), show(on, 3))
            });
        line(format!(
            "survivor gate {gate}: credit at the first elimination {before}; loses on points {beaten}, tied {tied}"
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
    let record = s.scoring_record();
    let zero_fouls = record.fouls.values().filter(|c| **c == zero()).count();
    line(format!(
        "scoring record: {} contributions by shot and target, {} beam fouls ({zero_fouls} at no cost), unpaid {}",
        record.contributions.len(),
        record.fouls.len(),
        show(&record.unpaid, 3)
    ));
    let faults: u64 = units.iter().map(|u| u.command_faults).sum();
    line(format!("ticks: {}, controller faults: {faults}", s.tick()));
    line(format!("final state hash: {:#018x}", s.state_hash()));
    out
}
