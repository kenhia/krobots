//! One segment: the tick, the controller interface, seeds and the replay
//! hash (ruleset v7 §10.1, §10.3; ref-6 §6).
//!
//! **The tick** (ruleset §10.1). Step 1 deploys the units due this tick,
//! lapses protection due at its start and recharges energy. Step 2 builds
//! one snapshot of the whole field *after every team's step 1* and makes
//! every team's observations from it, so no team's deployment can be seen
//! or missed because of the order teams are held in. Step 3 runs each
//! active unit's controller on that snapshot and collects every command.
//! Step 4 resolves all movement together and lapses protection for units
//! whose centre left their gate. Steps 5 and 6 are the weapons steps,
//! empty until sprint 002. Step 7 tests for the segment's end.
//!
//! **Fairness.** Teams are identified by the gate they hold, units by
//! team and roster position; nothing depends on the order teams were
//! listed in or the order units are held in, and [`Segment::permute_units`]
//! exists so tests can prove it.
//!
//! **Seeds** (ruleset §10.3). [`segment_seed`] derives a segment's seed
//! from the competition seed, the field and the gate assignment, and
//! [`derive_seed`] derives any later random outcome from a seed and a
//! stable event identity. This sprint draws nothing at random; the seed is
//! derived and recorded so results carry it from the start.

use crate::deployment::{spawn, Protection, Schedule, ScheduleError};
use crate::field::Field;
use crate::geom::{Circle, Rect, Vec2};
use crate::movement::{recharge, resolve_movement, Body, MoveCommand, Surroundings};
use crate::roster::{BuiltRoster, Roster, RosterError};
use crate::sensing::{
    sense, FieldBlocks, PadState, SeenUnit, TeamId, TeamPicture, UnitState, UnitUid, World,
};
use crate::unit::{Rules, RulesProblem, UnitSpec};

/// Fewest teams on a field (ruleset §1: two to five).
pub const MIN_TEAMS: usize = 2;
/// Most teams on a field.
pub const MAX_TEAMS: usize = 5;

/// A unit controller (ref-6 §6). Each tick it gives one movement command;
/// firing requests arrive with weapons. It sees only its [`View`].
pub trait Controller {
    /// This tick's command.
    fn command(&mut self, view: &View) -> MoveCommand;
}

/// A team's code: it makes one controller per unit as the unit deploys.
/// Coaches and orders arrive in a later sprint.
pub trait TeamProgram {
    /// The program's name, recorded with every result.
    fn name(&self) -> &str;
    /// Its version, recorded with every result (ruleset §10.3).
    fn version(&self) -> &str;
    /// The controller for roster unit `roster_index`, built as `spec`.
    fn controller(&self, roster_index: usize, spec: &UnitSpec) -> Box<dyn Controller>;
}

/// The unit a controller runs, as its own controller knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnUnit {
    /// Its place in the team's roster.
    pub roster_index: usize,
    /// Centre.
    pub pos: Vec2,
    /// Heading.
    pub heading: f64,
    /// Speed, m/tick, negative in reverse.
    pub speed: f64,
    /// Velocity after the last movement step.
    pub velocity: Vec2,
    /// Energy in store.
    pub energy: f64,
    /// Under deployment protection.
    pub protected: bool,
    /// Its launch pad's centre.
    pub pad: Vec2,
}

/// A friendly unit's last report (ruleset §6.2, §7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FriendStatus {
    /// Not yet deployed.
    Waiting {
        /// The tick it deploys on.
        deploys_on: u32,
    },
    /// Active.
    Active {
        /// Centre.
        pos: Vec2,
        /// Heading.
        heading: f64,
        /// Velocity.
        velocity: Vec2,
        /// Under deployment protection.
        protected: bool,
    },
}

/// One entry of a team's own roster, with its last report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FriendlyReport {
    /// Place in the roster.
    pub roster_index: usize,
    /// Last report.
    pub status: FriendStatus,
}

/// What a team knows of the field before it has seen any of it: the
/// bounds and its own gate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arena {
    /// Field width.
    pub width: f64,
    /// Field height.
    pub height: f64,
    /// The team's own gate rectangle.
    pub gate: Rect,
}

/// Everything a controller may see on one tick.
#[derive(Clone, Copy, Debug)]
pub struct View<'a> {
    /// The tick.
    pub tick: u32,
    /// Its own unit.
    pub me: OwnUnit,
    /// Its own unit's built design (a team knows its own roster).
    pub spec: &'a UnitSpec,
    /// The team's roster with each unit's last report, in roster order.
    pub team: &'a [FriendlyReport],
    /// The team picture, this tick's observations included.
    pub picture: &'a TeamPicture,
    /// The field as the team knows it before sensing.
    pub arena: &'a Arena,
}

/// One team entering a segment.
pub struct TeamEntry {
    /// The gate it holds, by the field's gate number.
    pub gate: u32,
    /// Its roster.
    pub roster: Roster,
    /// Its code.
    pub program: Box<dyn TeamProgram>,
}

/// Why a segment could not be set up.
#[derive(Clone, Debug, PartialEq)]
pub enum SetupError {
    /// The rules data is broken ([`Rules::check`]); nothing was built.
    Rules(Vec<RulesProblem>),
    /// Fewer than [`MIN_TEAMS`] or more than [`MAX_TEAMS`] teams.
    TeamCount(usize),
    /// No gate with this number on the field.
    UnknownGate(u32),
    /// Two teams given the same gate.
    DuplicateGate(u32),
    /// A roster is illegal.
    Roster {
        /// The team's gate.
        gate: u32,
        /// Every reason.
        errors: Vec<RosterError>,
    },
    /// A roster does not fit its gate.
    Schedule {
        /// The team's gate.
        gate: u32,
        /// Why.
        error: ScheduleError,
    },
}

struct TeamRun {
    id: TeamId,
    gate_number: u32,
    roster: BuiltRoster,
    schedule: Schedule,
    program: Box<dyn TeamProgram>,
    picture: TeamPicture,
    arena: Arena,
}

struct Unit {
    uid: UnitUid,
    team: TeamId,
    roster_index: usize,
    body: Body,
    protection: Protection,
    controller: Box<dyn Controller>,
    command_faults: u32,
}

/// A unit's state at the end of a tick, for results and tests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitSummary {
    /// Its team's gate number.
    pub gate: u32,
    /// Its place in its roster.
    pub roster_index: usize,
    /// Centre.
    pub pos: Vec2,
    /// Heading.
    pub heading: f64,
    /// Speed.
    pub speed: f64,
    /// Energy.
    pub energy: f64,
    /// Under deployment protection.
    pub protected: bool,
    /// Commands replaced because they were not finite (review M6).
    pub command_faults: u32,
}

/// A team's position at the end of a tick, for results.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamSummary {
    /// Its gate number.
    pub gate: u32,
    /// Roster name.
    pub roster: String,
    /// Program name.
    pub program: String,
    /// Program version.
    pub version: String,
    /// Units in the roster.
    pub roster_units: usize,
    /// Units deployed so far.
    pub deployed: usize,
    /// Enemy contacts in its picture.
    pub contacts: usize,
    /// Obstacle blocks discovered.
    pub blocks: usize,
    /// Enemy gates discovered.
    pub gates: usize,
    /// Launch pads observed.
    pub pads: usize,
}

/// One segment in play.
pub struct Segment {
    rules: Rules,
    field: Field,
    blocks: FieldBlocks,
    gate_teams: Vec<Option<TeamId>>,
    seed: u64,
    tick: u32,
    teams: Vec<TeamRun>,
    units: Vec<Unit>,
}

impl Segment {
    /// Sets a segment up. `Rules::check` runs first: broken rules data is
    /// refused before any unit is built. Teams may be listed in any order.
    pub fn new(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
    ) -> Result<Self, SetupError> {
        let problems = rules.check();
        if !problems.is_empty() {
            return Err(SetupError::Rules(problems));
        }
        if !(MIN_TEAMS..=MAX_TEAMS).contains(&entries.len()) {
            return Err(SetupError::TeamCount(entries.len()));
        }
        let mut gate_teams = vec![None; field.gates.len()];
        let mut teams = Vec::with_capacity(entries.len());
        for entry in entries {
            let gi = field
                .gates
                .iter()
                .position(|g| g.number == entry.gate)
                .ok_or(SetupError::UnknownGate(entry.gate))?;
            if gate_teams[gi].is_some() {
                return Err(SetupError::DuplicateGate(entry.gate));
            }
            let id = TeamId(u8::try_from(gi).map_err(|_| SetupError::UnknownGate(entry.gate))?);
            gate_teams[gi] = Some(id);
            let roster =
                rules
                    .build_roster(&entry.roster)
                    .map_err(|errors| SetupError::Roster {
                        gate: entry.gate,
                        errors,
                    })?;
            let gate = &field.gates[gi];
            let schedule =
                Schedule::new(gate, &rules.params, roster.units.len()).map_err(|error| {
                    SetupError::Schedule {
                        gate: entry.gate,
                        error,
                    }
                })?;
            teams.push(TeamRun {
                id,
                gate_number: entry.gate,
                roster,
                schedule,
                program: entry.program,
                picture: TeamPicture::new(id),
                arena: Arena {
                    width: field.width,
                    height: field.height,
                    gate: gate.area,
                },
            });
        }
        let assignment: Vec<(u32, &str)> = teams
            .iter()
            .map(|t| (t.gate_number, t.roster.name.as_str()))
            .collect();
        let seed = segment_seed(competition_seed, &field.name, &assignment);
        let blocks = FieldBlocks::new(&field);
        Ok(Self {
            rules,
            field,
            blocks,
            gate_teams,
            seed,
            tick: 0,
            teams,
            units: Vec::new(),
        })
    }

    /// The next tick to play; equal to the segment length once finished.
    pub fn tick(&self) -> u32 {
        self.tick
    }

    /// The segment's seed.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Whether every tick has been played.
    pub fn finished(&self) -> bool {
        self.tick >= self.rules.params.segment_ticks
    }

    fn team(&self, id: TeamId) -> &TeamRun {
        self.teams.iter().find(|t| t.id == id).expect("known team")
    }

    /// Plays one tick.
    pub fn step(&mut self) {
        assert!(!self.finished(), "the segment is over");
        let t = self.tick;
        let params = &self.rules.params;

        // Step 1: deploy, lapse protection, recharge.
        for team in &self.teams {
            for slot in team.schedule.deploying_on(t) {
                let spec = &team.roster.units[slot.index];
                self.units.push(Unit {
                    uid: unit_uid(team.id, slot.index),
                    team: team.id,
                    roster_index: slot.index,
                    body: spawn(spec, slot),
                    protection: Protection::new(t, params),
                    controller: team.program.controller(slot.index, spec),
                    command_faults: 0,
                });
            }
        }
        let teams = &self.teams;
        let spec_of = |u: &Unit| -> &UnitSpec {
            let team = teams.iter().find(|x| x.id == u.team).expect("known team");
            &team.roster.units[u.roster_index]
        };
        for u in &mut self.units {
            u.protection.start_of_tick(t);
            let spec = spec_of(u);
            u.body.energy = recharge(u.body.energy, spec.energy_capacity, spec.recharge);
        }

        // Step 2: one snapshot of every team's post-deployment state, then
        // every team's observations from it.
        let mut seen: Vec<SeenUnit> = self
            .units
            .iter()
            .map(|u| {
                let spec = spec_of(u);
                SeenUnit {
                    uid: u.uid,
                    team: u.team,
                    pos: u.body.pos,
                    heading: u.body.heading,
                    velocity: u.body.velocity,
                    radius: u.body.radius,
                    size: spec.size,
                    state: UnitState::Active {
                        protected: u.protection.is_on(),
                    },
                    sensors: spec.sensors.clone(),
                }
            })
            .collect();
        seen.sort_by_key(|s| s.uid);
        let mut team_ids: Vec<TeamId> = self.teams.iter().map(|t| t.id).collect();
        team_ids.sort();
        let pads: Vec<PadState> = team_ids
            .iter()
            .flat_map(|&id| self.team(id).schedule.slots.iter())
            .map(|slot| PadState {
                disc: slot.pad,
                closed: slot.tick > t,
            })
            .collect();
        let world = World {
            field: &self.field,
            blocks: &self.blocks,
            gate_teams: &self.gate_teams,
            pads: &pads,
            units: &seen,
        };
        for team in &mut self.teams {
            sense(&world, &mut team.picture, t);
        }

        // Step 3: every active unit's controller, on that snapshot.
        let reports: Vec<(TeamId, Vec<FriendlyReport>)> = self
            .teams
            .iter()
            .map(|team| {
                let list = team
                    .schedule
                    .slots
                    .iter()
                    .map(|slot| {
                        let status = match self
                            .units
                            .iter()
                            .find(|u| u.team == team.id && u.roster_index == slot.index)
                        {
                            Some(u) => FriendStatus::Active {
                                pos: u.body.pos,
                                heading: u.body.heading,
                                velocity: u.body.velocity,
                                protected: u.protection.is_on(),
                            },
                            None => FriendStatus::Waiting {
                                deploys_on: slot.tick,
                            },
                        };
                        FriendlyReport {
                            roster_index: slot.index,
                            status,
                        }
                    })
                    .collect();
                (team.id, list)
            })
            .collect();
        let teams = &self.teams;
        let mut commands = Vec::with_capacity(self.units.len());
        for u in &mut self.units {
            let team = teams.iter().find(|x| x.id == u.team).expect("known team");
            let report = &reports
                .iter()
                .find(|(id, _)| *id == u.team)
                .expect("known team")
                .1;
            let view = View {
                tick: t,
                me: OwnUnit {
                    roster_index: u.roster_index,
                    pos: u.body.pos,
                    heading: u.body.heading,
                    speed: u.body.speed,
                    velocity: u.body.velocity,
                    energy: u.body.energy,
                    protected: u.protection.is_on(),
                    pad: team.schedule.slots[u.roster_index].pad.centre,
                },
                spec: &team.roster.units[u.roster_index],
                team: report,
                picture: &team.picture,
                arena: &team.arena,
            };
            commands.push(Some(u.controller.command(&view)));
        }

        // Step 4: all movement together, then protection for units that
        // left their gate.
        let closed: Vec<Circle> = pads.iter().filter(|p| p.closed).map(|p| p.disc).collect();
        let env = Surroundings::of(&self.field, closed);
        let mut bodies: Vec<Body> = self.units.iter().map(|u| u.body.clone()).collect();
        let outcomes = resolve_movement(&env, &mut bodies, &commands);
        for ((u, body), outcome) in self.units.iter_mut().zip(bodies).zip(outcomes) {
            u.body = body;
            if outcome.command_fault {
                u.command_faults += 1;
            }
            let gate = &self.field.gates[usize::from(u.team.0)];
            u.protection.after_movement(u.body.pos, gate);
        }

        // Steps 5 and 6: weapons, from sprint 002.
        // Step 7: the segment ends after its last tick.
        self.tick += 1;
    }

    /// Plays every remaining tick.
    pub fn run_to_end(&mut self) {
        while !self.finished() {
            self.step();
        }
    }

    /// Reorders the units the engine holds, by a key. A fairness test hook:
    /// it must change nothing about any result.
    pub fn permute_units(&mut self, key: u64) {
        self.units
            .sort_by_key(|u| derive_seed(key, &[u64::from(u.uid.0)]));
    }

    /// Every deployed unit, ordered by gate and roster position.
    pub fn units(&self) -> Vec<UnitSummary> {
        let mut v: Vec<(UnitUid, UnitSummary)> = self
            .units
            .iter()
            .map(|u| {
                (
                    u.uid,
                    UnitSummary {
                        gate: self.team(u.team).gate_number,
                        roster_index: u.roster_index,
                        pos: u.body.pos,
                        heading: u.body.heading,
                        speed: u.body.speed,
                        energy: u.body.energy,
                        protected: u.protection.is_on(),
                        command_faults: u.command_faults,
                    },
                )
            })
            .collect();
        v.sort_by_key(|(uid, _)| *uid);
        v.into_iter().map(|(_, s)| s).collect()
    }

    /// Every team, ordered by gate.
    pub fn teams(&self) -> Vec<TeamSummary> {
        let mut v: Vec<(TeamId, TeamSummary)> = self
            .teams
            .iter()
            .map(|t| {
                (
                    t.id,
                    TeamSummary {
                        gate: t.gate_number,
                        roster: t.roster.name.clone(),
                        program: t.program.name().to_string(),
                        version: t.program.version().to_string(),
                        roster_units: t.roster.units.len(),
                        deployed: self.units.iter().filter(|u| u.team == t.id).count(),
                        contacts: t.picture.contacts().len(),
                        blocks: t.picture.obstacles().iter().map(|o| o.blocks.len()).sum(),
                        gates: t.picture.gates().len(),
                        pads: t.picture.pads().len(),
                    },
                )
            })
            .collect();
        v.sort_by_key(|(id, _)| *id);
        v.into_iter().map(|(_, s)| s).collect()
    }

    /// A team's picture, by gate number.
    pub fn picture(&self, gate: u32) -> Option<&TeamPicture> {
        self.teams
            .iter()
            .find(|t| t.gate_number == gate)
            .map(|t| &t.picture)
    }

    /// A hash of the whole state: the tick, every unit and every team
    /// picture, bit for bit. Two runs that agree here agree on everything
    /// this sprint simulates (ruleset §10.3 "Replay tests compare final
    /// state").
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv::new();
        h.word(u64::from(self.tick));
        h.word(self.seed);
        for u in self.units() {
            h.word(u64::from(u.gate));
            h.word(u.roster_index as u64);
            h.vec(u.pos);
            h.f(u.heading);
            h.f(u.speed);
            h.f(u.energy);
            h.word(u64::from(u.protected));
            h.word(u64::from(u.command_faults));
        }
        let mut teams: Vec<&TeamRun> = self.teams.iter().collect();
        teams.sort_by_key(|t| t.id);
        for t in teams {
            let p = &t.picture;
            h.word(u64::from(t.id.0));
            for o in p.contacts() {
                h.word(u64::from(o.contact.0));
                h.vec(o.pos);
                h.vec(o.velocity);
                h.word(o.size as u64);
                h.word(u64::from(o.team.0));
                h.word(match o.state {
                    UnitState::Active { protected: false } => 0,
                    UnitState::Active { protected: true } => 1,
                    UnitState::Stunned => 2,
                    UnitState::Disabled => 3,
                });
                h.word(u64::from(o.tick));
            }
            for o in p.obstacles() {
                h.word(u64::from(o.id.0));
                for (cell, _) in o.blocks {
                    h.word(cell.0 as u64);
                    h.word(cell.1 as u64);
                }
            }
            for g in p.gates() {
                h.vec(g.area.min);
                h.word(u64::from(g.team.0));
                h.word(u64::from(g.tick));
            }
            for pad in p.pads() {
                h.vec(pad.disc.centre);
                h.word(u64::from(pad.seen_closed));
                h.word(pad.seen_open.map_or(u64::MAX, u64::from));
            }
        }
        h.finish()
    }
}

fn unit_uid(team: TeamId, roster_index: usize) -> UnitUid {
    UnitUid((u32::from(team.0) << 16) | roster_index as u32)
}

/// FNV-1a over 64-bit words, little-endian bytes. Stable across runs,
/// builds and machines (unlike `std`'s hashers, which promise none of it).
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= u64::from(x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn word(&mut self, w: u64) {
        self.bytes(&w.to_le_bytes());
    }

    fn f(&mut self, x: f64) {
        self.word(x.to_bits());
    }

    fn vec(&mut self, v: Vec2) {
        self.f(v.x);
        self.f(v.y);
    }

    /// FNV-1a, finished with the SplitMix64 mixer so nearby inputs give
    /// unrelated seeds.
    fn finish(&self) -> u64 {
        let mut z = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// A segment's seed from the competition seed, the field's name and the
/// gate assignment (ruleset §10.3). The assignment is `(gate number, roster
/// name)` pairs in any order: they are sorted by gate first, so the seed
/// does not depend on how teams were listed or which segment ran first.
pub fn segment_seed(competition_seed: u64, field: &str, assignment: &[(u32, &str)]) -> u64 {
    let mut pairs = assignment.to_vec();
    pairs.sort_by_key(|p| p.0);
    let mut h = Fnv::new();
    h.word(competition_seed);
    h.word(field.len() as u64);
    h.bytes(field.as_bytes());
    for (gate, name) in pairs {
        h.word(u64::from(gate));
        h.word(name.len() as u64);
        h.bytes(name.as_bytes());
    }
    h.finish()
}

/// A random outcome's seed from a segment seed and a stable event identity
/// (ruleset §10.3: tick, firing unit, emitter), so one team's extra event
/// cannot shift another's rolls.
pub fn derive_seed(seed: u64, event: &[u64]) -> u64 {
    let mut h = Fnv::new();
    h.word(seed);
    for &w in event {
        h.word(w);
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Gate, Inward};
    use crate::unit::UnitChoice;

    struct Still;
    impl Controller for Still {
        fn command(&mut self, _: &View) -> MoveCommand {
            MoveCommand::default()
        }
    }

    struct Forward(f64);
    impl Controller for Forward {
        fn command(&mut self, _: &View) -> MoveCommand {
            MoveCommand {
                target_speed: self.0,
                turn: 0.0,
            }
        }
    }

    /// A program whose every unit gets the same controller.
    struct Program(fn() -> Box<dyn Controller>);
    impl TeamProgram for Program {
        fn name(&self) -> &str {
            "test"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: usize, _: &UnitSpec) -> Box<dyn Controller> {
            (self.0)()
        }
    }

    fn entry(gate: u32, units: usize, make: fn() -> Box<dyn Controller>) -> TeamEntry {
        TeamEntry {
            gate,
            roster: Roster::from_groups(format!("gate {gate}"), vec![(units, UnitChoice::Trooper)]),
            program: Box::new(Program(make)),
        }
    }

    /// Two one-pad gates whose pads are 35 m apart: inside proximity range.
    fn close_quarters() -> Field {
        let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
        Field {
            name: "close quarters".into(),
            width: 300.0,
            height: 200.0,
            gates: vec![
                Gate::with_cell_pads(1, rect(100.0, 80.0, 130.0, 110.0), Inward::PlusX, 30.0),
                Gate::with_cell_pads(2, rect(135.0, 80.0, 165.0, 110.0), Inward::MinusX, 30.0),
            ],
            obstacles: vec![],
        }
    }

    #[test]
    fn broken_rules_are_refused_before_anything_is_built() {
        let mut rules = Rules::ref6();
        rules.movement.speed_cap = f64::NAN;
        // The roster would also be refused; the rules are reported, alone.
        let r = Segment::new(
            rules,
            Field::crossroads(),
            vec![
                entry(1, 99, || Box::new(Still)),
                entry(2, 1, || Box::new(Still)),
            ],
            7,
        );
        assert!(
            matches!(r, Err(SetupError::Rules(p)) if p == vec![RulesProblem::NotPositive("speed_cap")])
        );
    }

    #[test]
    fn setup_refuses_bad_gate_assignments() {
        let still = || -> Box<dyn Controller> { Box::new(Still) };
        let f = Field::crossroads;
        let r = Segment::new(Rules::ref6(), f(), vec![entry(1, 1, still)], 0);
        assert!(matches!(r, Err(SetupError::TeamCount(1))));
        let r = Segment::new(
            Rules::ref6(),
            f(),
            vec![entry(1, 1, still), entry(9, 1, still)],
            0,
        );
        assert!(matches!(r, Err(SetupError::UnknownGate(9))));
        let r = Segment::new(
            Rules::ref6(),
            f(),
            vec![entry(1, 1, still), entry(1, 1, still)],
            0,
        );
        assert!(matches!(r, Err(SetupError::DuplicateGate(1))));
        let r = Segment::new(
            Rules::ref6(),
            close_quarters(),
            vec![entry(1, 2, still), entry(2, 1, still)],
            0,
        );
        assert!(matches!(r, Err(SetupError::Schedule { gate: 1, .. })));
    }

    /// Korg:5533: the snapshot holds every team's step 1 before any team
    /// observes. With protection off, two units deploying on tick 0 see each
    /// other on tick 0, whichever team is listed first.
    #[test]
    fn every_team_observes_the_complete_post_deployment_snapshot() {
        let mut rules = Rules::ref6();
        rules.params.protection_ticks = 0;
        for order in [[1, 2], [2, 1]] {
            let entries = order
                .iter()
                .map(|&g| entry(g, 1, || Box::new(Still)))
                .collect();
            let mut s = Segment::new(rules.clone(), close_quarters(), entries, 3).unwrap();
            s.step();
            for gate in [1, 2] {
                let c = s.picture(gate).unwrap().contacts();
                assert_eq!(c.len(), 1, "gate {gate}, order {order:?}");
                assert_eq!(c[0].tick, 0);
            }
        }
    }

    #[test]
    fn protected_units_drive_but_do_not_look_until_protection_lapses() {
        let mut s = Segment::new(
            Rules::ref6(),
            close_quarters(),
            vec![
                entry(1, 1, || Box::new(Still)),
                entry(2, 1, || Box::new(Still)),
            ],
            3,
        )
        .unwrap();
        for _ in 0..60 {
            s.step();
        }
        assert!(s.picture(1).unwrap().contacts().is_empty());
        // Ticks 0 to 59 played: protection lapses at the start of tick 60.
        assert!(s.units().iter().all(|u| u.protected));
        s.step();
        assert!(s.units().iter().all(|u| !u.protected));
        assert_eq!(s.picture(1).unwrap().contacts()[0].tick, 60);
    }

    #[test]
    fn a_unit_leaving_its_gate_loses_protection_and_faults_are_counted() {
        struct Nan;
        impl Controller for Nan {
            fn command(&mut self, _: &View) -> MoveCommand {
                MoveCommand {
                    target_speed: f64::NAN,
                    turn: 0.0,
                }
            }
        }
        let mut s = Segment::new(
            Rules::ref6(),
            Field::crossroads(),
            vec![
                entry(1, 1, || Box::new(Forward(2.0))),
                entry(2, 1, || Box::new(Nan)),
            ],
            3,
        )
        .unwrap();
        let mut left_on = None;
        for _ in 0..40 {
            let t = s.tick();
            s.step();
            if left_on.is_none() && !s.units()[0].protected {
                left_on = Some(t);
            }
        }
        // Pad 0 of gate 1 is at x = 195 in a gate ending at x = 210.
        let u = s.units();
        assert!(left_on.is_some_and(|t| t < 40), "{left_on:?}");
        assert!(u[0].pos.x > 210.0);
        assert_eq!((u[1].command_faults, u[1].speed), (40, 0.0));
    }

    #[test]
    fn seeds_depend_on_the_assignment_not_its_listing_order() {
        let a = segment_seed(42, "Crossroads", &[(1, "x"), (2, "y")]);
        assert_eq!(a, segment_seed(42, "Crossroads", &[(2, "y"), (1, "x")]));
        assert_ne!(a, segment_seed(42, "Crossroads", &[(1, "y"), (2, "x")]));
        assert_ne!(a, segment_seed(43, "Crossroads", &[(1, "x"), (2, "y")]));
        assert_ne!(a, segment_seed(42, "Other", &[(1, "x"), (2, "y")]));
        assert_ne!(derive_seed(a, &[1, 2]), derive_seed(a, &[2, 1]));
    }

    #[test]
    fn the_controller_view_carries_no_engine_identity() {
        // The picture's debug view is what a controller could print; it
        // must not show engine unit identities.
        let mut rules = Rules::ref6();
        rules.params.protection_ticks = 0;
        let mut s = Segment::new(
            rules,
            close_quarters(),
            vec![
                entry(1, 1, || Box::new(Still)),
                entry(2, 1, || Box::new(Still)),
            ],
            3,
        )
        .unwrap();
        s.step();
        let text = format!("{:?}", s.picture(1).unwrap());
        assert!(!text.contains("UnitUid"), "{text}");
        assert!(text.contains("ContactId"), "{text}");
    }
}
