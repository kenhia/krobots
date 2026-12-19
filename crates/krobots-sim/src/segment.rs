//! One segment: the tick, the controller interface, seeds and the replay
//! hash (ruleset v8 §10.1, §10.3; ref-7 §6).
//!
//! **The tick** (ruleset §10.1 [council], T1). Step 1 deploys the units
//! due this tick, lapses protection due at its start and recharges energy.
//! Step 2 builds one snapshot of the whole field *after every team's step
//! 1* and makes every team's observations from it, once, so no team's
//! deployment can be seen or missed because of the order teams are held
//! in. Step 3 runs each active unit's controller on that snapshot and
//! collects every command. Step 4 resolves all movement together and lapses
//! protection for units whose centre left their gate. Steps 5 and 6 are the
//! weapons steps, empty until sprint 002. Step 7 tests for the segment's
//! end; it makes no second sensing pass.
//!
//! **Entry.** [`Segment::new`] checks the rules data, then the field
//! (ref-7 §9.1), before it builds anything.
//!
//! **Identities.** Inside the engine a team is the number of the gate it
//! holds and a unit is its team and roster position, so nothing depends on
//! the order teams, units, gates or obstacles are listed in. A controller
//! sees none of these: it sees team labels local to its own team, contact
//! and obstacle identities local to its own team, and its own roster
//! (N3, N5).
//!
//! **Seeds** (ruleset §10.3). [`segment_seed`] derives a segment's seed
//! from the competition seed, the field and the gate assignment, naming
//! each entrant by a stable identity (N11); [`derive_seed`] derives any
//! later random outcome from a seed and a stable event identity. This
//! sprint draws nothing at random.
//!
//! **Replay.** [`Segment::state_hash`] hashes the complete canonical engine
//! state, every team picture with its identity maps, and each controller's
//! own declared state ([`Controller::replay_state`]).
//!
//! What a controller may know (ruleset v8 §2, §6.2 [council], T2 and T3)
//! is exactly its [`View`]. Nothing else is reachable:
//!
//! ```compile_fail
//! use krobots_sim::sensing::sense; // the update machinery is crate-private
//! ```
//!
//! ```compile_fail
//! use krobots_sim::sensing::UnitUid; // engine identities are crate-private
//! ```
//!
//! ```compile_fail
//! use krobots_sim::sensing::TeamPicture; // so are the identity maps
//! ```
//!
//! ```
//! use krobots_sim::sensing::{Picture, TeamLabel}; // what a team may hold
//! ```

use crate::deployment::{spawn, Protection, Schedule, ScheduleError};
use crate::field::Field;
use crate::geom::{Circle, Rect, Vec2};
use crate::hash::Fnv;
use crate::movement::{recharge, resolve_movement, Body, MoveCommand, Surroundings};
use crate::roster::{BuiltRoster, Roster, RosterError};
use crate::sensing::{
    sense, FieldBlocks, PadState, Picture, SeenUnit, TeamId, TeamPicture, UnitState, UnitUid, World,
};
use crate::unit::{Rules, RulesProblem, UnitSpec};
use crate::validity::{check_field, FieldViolation};

/// Fewest teams on a field (ruleset §1: two to five).
pub const MIN_TEAMS: usize = 2;
/// Most teams on a field.
pub const MAX_TEAMS: usize = 5;

/// A unit controller (ref-7 §6). Each tick it gives one movement command;
/// firing requests arrive with weapons. It sees only its [`View`].
pub trait Controller {
    /// This tick's command.
    fn command(&mut self, view: &View) -> MoveCommand;

    /// The controller's private state, as words, for replay comparison
    /// (N8): the state hash covers it, so two runs that agree on the hash
    /// agree on what every controller will do next.
    ///
    /// The contract (council, sprint 001 checkpoint 4, Astra's wording):
    /// "A controller must declare all persistent private state that can
    /// affect a future command. Its replay-state operation must be
    /// deterministic and side-effect-free. The empty default is for
    /// stateless controllers. Replay comparisons assume identical fixed
    /// match inputs and complete declarations by team authors." Likewise a
    /// [`TeamProgram`] must hold no mutable state that affects future
    /// deployments outside this contract.
    fn replay_state(&self) -> Vec<u64> {
        Vec::new()
    }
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

/// A friendly unit's last report (ruleset v8 §6.2 [council], T2). Current
/// IP and the stunned and disabled forms arrive with sprint 002.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FriendStatus {
    /// Not yet deployed.
    Waiting {
        /// The tick it deploys on.
        deploys_on: u32,
    },
    /// Active, protected or not.
    Active {
        /// Centre.
        pos: Vec2,
        /// Heading.
        heading: f64,
        /// Velocity.
        velocity: Vec2,
        /// Energy in store.
        energy: f64,
        /// Under deployment protection.
        protected: bool,
    },
}

/// One entry of a team's own roster, with its last report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FriendlyReport {
    /// Place in the roster.
    pub roster_index: usize,
    /// Its launch pad's centre.
    pub pad: Vec2,
    /// Last report.
    pub status: FriendStatus,
}

/// What a team knows of the field before it has seen any of it (ruleset
/// v8 §2 [council], T3): the bounds, its own gate and the number of teams.
/// Its pads and schedule are in its roster reports.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arena {
    /// Field width.
    pub width: f64,
    /// Field height.
    pub height: f64,
    /// The team's own gate rectangle.
    pub gate: Rect,
    /// Its gate's inward heading.
    pub inward: f64,
    /// Teams taking part, its own included.
    pub teams: usize,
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
    pub picture: &'a Picture,
    /// The field as the team knows it before sensing.
    pub arena: &'a Arena,
}

/// One team entering a segment.
pub struct TeamEntry {
    /// A stable identity for the entrant, independent of its roster,
    /// program, listing order and gate (N11). Never shown to controllers.
    pub entrant: u64,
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
    /// The field is not valid under these rules ([`check_field`]).
    Field(Vec<FieldViolation>),
    /// Fewer than [`MIN_TEAMS`] or more than [`MAX_TEAMS`] teams.
    TeamCount(usize),
    /// No gate with this number on the field.
    UnknownGate(u32),
    /// Two teams given the same gate.
    DuplicateGate(u32),
    /// Two teams given the same entrant identity.
    DuplicateEntrant(u64),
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
    /// Stable identity: the gate number.
    id: TeamId,
    /// Where its gate is in `field.gates`: storage only, never compared.
    gate_index: usize,
    entrant: u64,
    roster: BuiltRoster,
    schedule: Schedule,
    program: Box<dyn TeamProgram>,
    picture: TeamPicture,
    /// The controller-visible view of `picture`, rebuilt after sensing.
    view: Picture,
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
    /// Velocity.
    pub velocity: Vec2,
    /// Energy.
    pub energy: f64,
    /// Under deployment protection.
    pub protected: bool,
    /// Commands replaced because they were not finite (ref-7 §6, M6).
    pub command_faults: u32,
}

/// A team's position at the end of a tick, for results.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamSummary {
    /// Its gate number.
    pub gate: u32,
    /// Its entrant identity.
    pub entrant: u64,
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
    /// Sets a segment up. The rules data is checked first, then the field
    /// (ref-7 §9.1), before any unit is built. Teams may be listed in any
    /// order.
    pub fn new(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
    ) -> Result<Self, SetupError> {
        Self::build(rules, field, entries, competition_seed, true)
    }

    /// As [`Segment::new`] without the field checks: for synthetic test
    /// scenes that are deliberately not valid fields.
    #[cfg(test)]
    pub(crate) fn new_unvalidated(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
    ) -> Result<Self, SetupError> {
        Self::build(rules, field, entries, competition_seed, false)
    }

    fn build(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
        validate: bool,
    ) -> Result<Self, SetupError> {
        let problems = rules.check();
        if !problems.is_empty() {
            return Err(SetupError::Rules(problems));
        }
        if validate {
            let violations = check_field(&field, &rules);
            if !violations.is_empty() {
                return Err(SetupError::Field(violations));
            }
        }
        if !(MIN_TEAMS..=MAX_TEAMS).contains(&entries.len()) {
            return Err(SetupError::TeamCount(entries.len()));
        }
        let team_count = entries.len();
        let mut gate_teams = vec![None; field.gates.len()];
        let mut teams: Vec<TeamRun> = Vec::with_capacity(entries.len());
        for entry in entries {
            let gi = field
                .gates
                .iter()
                .position(|g| g.number == entry.gate)
                .ok_or(SetupError::UnknownGate(entry.gate))?;
            if gate_teams[gi].is_some() {
                return Err(SetupError::DuplicateGate(entry.gate));
            }
            if teams.iter().any(|t| t.entrant == entry.entrant) {
                return Err(SetupError::DuplicateEntrant(entry.entrant));
            }
            let id = TeamId(entry.gate);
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
            let picture = TeamPicture::new(id);
            teams.push(TeamRun {
                id,
                gate_index: gi,
                entrant: entry.entrant,
                roster,
                schedule,
                program: entry.program,
                view: picture.view(),
                picture,
                arena: Arena {
                    width: field.width,
                    height: field.height,
                    gate: gate.area,
                    inward: gate.inward.heading(),
                    teams: team_count,
                },
            });
        }
        let assignment: Vec<(u32, u64)> = teams.iter().map(|t| (t.id.0, t.entrant)).collect();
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
        // every team's observations from it. (Sprint 002: the state below
        // comes from each unit's lifecycle, not always Active.)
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
            team.view = team.picture.view();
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
                                energy: u.body.energy,
                                protected: u.protection.is_on(),
                            },
                            None => FriendStatus::Waiting {
                                deploys_on: slot.tick,
                            },
                        };
                        FriendlyReport {
                            roster_index: slot.index,
                            pad: slot.pad.centre,
                            status,
                        }
                    })
                    .collect();
                (team.id, list)
            })
            .collect();
        let teams = &self.teams;
        let mut commands = Vec::with_capacity(self.units.len());
        // (Sprint 002: only active units' controllers run.)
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
                picture: &team.view,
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
        let teams = &self.teams;
        for ((u, body), outcome) in self.units.iter_mut().zip(bodies).zip(outcomes) {
            u.body = body;
            if outcome.command_fault {
                u.command_faults += 1;
            }
            let team = teams.iter().find(|x| x.id == u.team).expect("known team");
            u.protection
                .after_movement(u.body.pos, &self.field.gates[team.gate_index]);
        }

        // Steps 5 and 6: weapons, from sprint 002.
        // Step 7: the segment ends after its last tick. No second sensing
        // pass (T1).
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
        self.units.sort_by_key(|u| derive_seed(key, &[u.uid.0]));
    }

    fn sorted_units(&self) -> Vec<&Unit> {
        let mut v: Vec<&Unit> = self.units.iter().collect();
        v.sort_by_key(|u| u.uid);
        v
    }

    /// Every deployed unit, ordered by gate number and roster position.
    pub fn units(&self) -> Vec<UnitSummary> {
        self.sorted_units()
            .into_iter()
            .map(|u| UnitSummary {
                gate: u.team.0,
                roster_index: u.roster_index,
                pos: u.body.pos,
                heading: u.body.heading,
                speed: u.body.speed,
                velocity: u.body.velocity,
                energy: u.body.energy,
                protected: u.protection.is_on(),
                command_faults: u.command_faults,
            })
            .collect()
    }

    /// Every unit's controller state ([`Controller::replay_state`]),
    /// ordered as [`Segment::units`].
    pub fn controller_states(&self) -> Vec<Vec<u64>> {
        self.sorted_units()
            .into_iter()
            .map(|u| u.controller.replay_state())
            .collect()
    }

    /// Every team, ordered by gate number.
    pub fn teams(&self) -> Vec<TeamSummary> {
        let mut v: Vec<&TeamRun> = self.teams.iter().collect();
        v.sort_by_key(|t| t.id);
        v.into_iter()
            .map(|t| {
                let p = &t.view;
                TeamSummary {
                    gate: t.id.0,
                    entrant: t.entrant,
                    roster: t.roster.name.clone(),
                    program: t.program.name().to_string(),
                    version: t.program.version().to_string(),
                    roster_units: t.roster.units.len(),
                    deployed: self.units.iter().filter(|u| u.team == t.id).count(),
                    contacts: p.contacts.len(),
                    blocks: p.obstacles.iter().map(|o| o.blocks.len()).sum(),
                    gates: p.gates.len(),
                    pads: p.pads.len(),
                }
            })
            .collect()
    }

    /// The controller-visible picture of the team at this gate.
    pub fn picture(&self, gate: u32) -> Option<&Picture> {
        self.teams.iter().find(|t| t.id.0 == gate).map(|t| &t.view)
    }

    /// A hash of the complete canonical state (N8): the tick and seed;
    /// every team with its entrant, roster size and whole picture,
    /// identity maps and counters included; every unit's body, protection,
    /// faults and controller state. Variable-length parts carry their
    /// lengths. Storage order (of teams, units, gates, obstacles) is not
    /// state and is not hashed.
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv::new();
        h.word(u64::from(self.tick));
        h.word(self.seed);
        let mut teams: Vec<&TeamRun> = self.teams.iter().collect();
        teams.sort_by_key(|t| t.id);
        h.len(teams.len());
        for t in teams {
            h.word(u64::from(t.id.0));
            h.word(t.entrant);
            h.len(t.roster.units.len());
            t.picture.hash_into(&mut h);
        }
        let units = self.sorted_units();
        h.len(units.len());
        for u in units {
            h.word(u.uid.0);
            h.word(u64::from(u.team.0));
            h.len(u.roster_index);
            let b = &u.body;
            h.vec(b.pos);
            h.f(b.heading);
            h.f(b.speed);
            h.f(b.energy);
            h.f(b.radius);
            h.vec(b.velocity);
            let (expires, on) = u.protection.parts();
            h.word(u64::from(expires));
            h.word(u64::from(on));
            h.word(u64::from(u.command_faults));
            let state = u.controller.replay_state();
            h.len(state.len());
            state.iter().for_each(|&w| h.word(w));
        }
        h.finish()
    }
}

/// A unit's engine identity: its team's gate number in the high 32 bits and
/// its roster index in the low 32, so every u32 gate number fits (P1).
fn unit_uid(team: TeamId, roster_index: usize) -> UnitUid {
    let index = u32::try_from(roster_index).expect("rosters are small");
    UnitUid(u64::from(team.0) << 32 | u64::from(index))
}

/// A segment's seed from the competition seed, the field's name and the
/// gate assignment (ruleset §10.3). The assignment is `(gate number,
/// entrant identity)` pairs in any order: they are sorted by gate first, so
/// the seed does not depend on how teams were listed or which segment ran
/// first, and two entrants exchanging gates give a different seed (N11).
pub fn segment_seed(competition_seed: u64, field: &str, assignment: &[(u32, u64)]) -> u64 {
    let mut pairs = assignment.to_vec();
    pairs.sort_by_key(|p| p.0);
    let mut h = Fnv::new();
    h.word(competition_seed);
    h.text(field);
    h.len(pairs.len());
    for (gate, entrant) in pairs {
        h.word(u64::from(gate));
        h.word(entrant);
    }
    h.finish()
}

/// A random outcome's seed from a segment seed and a stable event identity
/// (ruleset §10.3: tick, firing unit, emitter), so one team's extra event
/// cannot shift another's rolls.
pub fn derive_seed(seed: u64, event: &[u64]) -> u64 {
    let mut h = Fnv::new();
    h.word(seed);
    h.len(event.len());
    for &w in event {
        h.word(w);
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Gate, Inward};
    use crate::sensing::{ContactId, TeamLabel};
    use crate::unit::UnitChoice;
    use std::cell::RefCell;
    use std::rc::Rc;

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
        entry_with(gate, units, Box::new(Program(make)))
    }

    fn entry_with(gate: u32, units: usize, program: Box<dyn TeamProgram>) -> TeamEntry {
        TeamEntry {
            entrant: 100 + u64::from(gate),
            gate,
            roster: Roster::from_groups(format!("gate {gate}"), vec![(units, UnitChoice::Trooper)]),
            program,
        }
    }

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1))
    }

    /// Two one-pad gates whose pads are 35 m apart: inside proximity range.
    /// Not a valid field (one pad a gate, too small): a synthetic scene.
    fn close_quarters() -> Field {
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

    fn no_protection() -> Rules {
        let mut rules = Rules::ref6();
        rules.params.protection_ticks = 0;
        rules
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
        let mut twin = entry(2, 1, still);
        twin.entrant = 101;
        let r = Segment::new(Rules::ref6(), f(), vec![entry(1, 1, still), twin], 0);
        assert!(matches!(r, Err(SetupError::DuplicateEntrant(101))));
        let r = Segment::new_unvalidated(
            Rules::ref6(),
            close_quarters(),
            vec![entry(1, 2, still), entry(2, 1, still)],
            0,
        );
        assert!(matches!(r, Err(SetupError::Schedule { gate: 1, .. })));
    }

    /// What one unit was given each tick: its own position and every
    /// contact's position in the picture.
    type Log = Rc<RefCell<Vec<(u32, Vec2, Vec<(ContactId, Vec2, u32)>)>>>;

    struct Recorder {
        log: Log,
        speed: f64,
    }
    impl Controller for Recorder {
        fn command(&mut self, view: &View) -> MoveCommand {
            let seen = view
                .picture
                .contacts
                .iter()
                .map(|o| (o.contact, o.pos, o.tick))
                .collect();
            self.log.borrow_mut().push((view.tick, view.me.pos, seen));
            MoveCommand {
                target_speed: self.speed,
                turn: 0.4,
            }
        }
    }
    struct Recording(Log, f64);
    impl TeamProgram for Recording {
        fn name(&self) -> &str {
            "recording"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: usize, _: &UnitSpec) -> Box<dyn Controller> {
            Box::new(Recorder {
                log: self.0.clone(),
                speed: self.1,
            })
        }
    }

    /// Korg:5533 and N13: the snapshot holds every team's step 1 before any
    /// team observes, and controllers run on it before anything moves. Two
    /// moving units deploying on tick 0 see each other on every tick, and
    /// the contact each is given is where the other was given itself,
    /// whichever team is listed first.
    #[test]
    fn every_team_observes_the_complete_post_deployment_snapshot() {
        let mut results = Vec::new();
        for order in [[1u32, 2], [2, 1]] {
            let logs: Vec<Log> = vec![Log::default(), Log::default()];
            let entries = order
                .iter()
                .map(|&g| {
                    let log = logs[g as usize - 1].clone();
                    entry_with(g, 1, Box::new(Recording(log, 0.5)))
                })
                .collect();
            let mut s =
                Segment::new_unvalidated(no_protection(), close_quarters(), entries, 3).unwrap();
            for _ in 0..5 {
                s.step();
            }
            let (one, two) = (logs[0].borrow().clone(), logs[1].borrow().clone());
            assert_eq!(one.len(), 5);
            for k in 0..5 {
                let t = k as u32;
                assert_eq!((one[k].0, two[k].0), (t, t));
                assert_eq!(one[k].2, vec![(ContactId(0), two[k].1, t)], "tick {t}");
                assert_eq!(two[k].2, vec![(ContactId(0), one[k].1, t)], "tick {t}");
            }
            // They did move.
            assert!(one[4].1 != one[0].1);
            results.push((one, two, s.state_hash()));
        }
        assert_eq!(results[0], results[1]);
    }

    /// N13: two enemies come into view on the same tick, and their spatial
    /// order is the opposite of their engine order (roster 0 deploys on the
    /// pad further right). Contact identities follow position, whatever
    /// the team order and however the engine holds its units.
    #[test]
    fn two_enemies_seen_at_once_are_numbered_by_position() {
        // Everyone deploys on tick 0; protection lapses at the start of
        // tick 2, so the observer first looks after the engine's units have
        // been reordered.
        let mut rules = Rules::ref6();
        rules.params.deployment_interval = 0;
        rules.params.protection_ticks = 2;
        let field = Field {
            name: "two at once".into(),
            width: 300.0,
            height: 200.0,
            gates: vec![
                Gate::with_cell_pads(1, rect(150.0, 110.0, 180.0, 140.0), Inward::MinusY, 30.0),
                Gate::with_cell_pads(2, rect(135.0, 80.0, 195.0, 110.0), Inward::PlusX, 30.0),
            ],
            obstacles: vec![],
        };
        assert_eq!(
            field.gates[1].pads,
            vec![Vec2::new(180.0, 95.0), Vec2::new(150.0, 95.0)]
        );
        let mut first = None;
        for order in [[1u32, 2], [2, 1]] {
            for key in [None, Some(1u64), Some(2), Some(3)] {
                let entries = order
                    .iter()
                    .map(|&g| entry(g, if g == 1 { 1 } else { 2 }, || Box::new(Still)))
                    .collect();
                let mut s =
                    Segment::new_unvalidated(rules.clone(), field.clone(), entries, 3).unwrap();
                for step in 0..3u64 {
                    if let Some(k) = key {
                        s.permute_units(k ^ step);
                    }
                    s.step();
                }
                let c = s.picture(1).unwrap().contacts.clone();
                assert_eq!(c.len(), 2);
                assert!(c.iter().all(|o| o.tick == 2));
                assert_eq!(
                    (c[0].contact, c[0].pos),
                    (ContactId(0), Vec2::new(150.0, 95.0))
                );
                assert_eq!(
                    (c[1].contact, c[1].pos),
                    (ContactId(1), Vec2::new(180.0, 95.0))
                );
                let h = s.state_hash();
                assert_eq!(*first.get_or_insert(h), h, "{order:?} {key:?}");
            }
        }
    }

    #[test]
    fn protected_units_do_not_look_until_protection_lapses() {
        let mut s = Segment::new_unvalidated(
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
        // Ticks 0 to 59 played: protection lapses at the start of tick 60.
        assert!(s.picture(1).unwrap().contacts.is_empty());
        assert!(s.units().iter().all(|u| u.protected));
        s.step();
        assert!(s.units().iter().all(|u| !u.protected));
        assert_eq!(s.picture(1).unwrap().contacts[0].tick, 60);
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
        let a = segment_seed(42, "Crossroads", &[(1, 7), (2, 8)]);
        assert_eq!(a, segment_seed(42, "Crossroads", &[(2, 8), (1, 7)]));
        // N11: the same two entrants exchanging gates.
        assert_ne!(a, segment_seed(42, "Crossroads", &[(1, 8), (2, 7)]));
        assert_ne!(a, segment_seed(43, "Crossroads", &[(1, 7), (2, 8)]));
        assert_ne!(a, segment_seed(42, "Other", &[(1, 7), (2, 8)]));
        assert_ne!(derive_seed(a, &[1, 2]), derive_seed(a, &[2, 1]));
    }

    /// T2 and T3: what a controller is told about its own team and field.
    #[test]
    fn a_controller_knows_its_roster_its_gate_and_how_many_teams_play() {
        type Seen = Rc<RefCell<Vec<(Vec<FriendlyReport>, Arena)>>>;
        struct Look(Seen);
        impl Controller for Look {
            fn command(&mut self, view: &View) -> MoveCommand {
                self.0.borrow_mut().push((view.team.to_vec(), *view.arena));
                MoveCommand::default()
            }
        }
        struct Looking(Seen);
        impl TeamProgram for Looking {
            fn name(&self) -> &str {
                "look"
            }
            fn version(&self) -> &str {
                "0"
            }
            fn controller(&self, _: usize, _: &UnitSpec) -> Box<dyn Controller> {
                Box::new(Look(self.0.clone()))
            }
        }
        let seen: Seen = Rc::default();
        let mut s = Segment::new(
            Rules::ref6(),
            Field::crossroads(),
            vec![
                entry_with(1, 2, Box::new(Looking(seen.clone()))),
                entry(2, 1, || Box::new(Still)),
            ],
            3,
        )
        .unwrap();
        s.step();
        let (team, arena) = seen.borrow()[0].clone();
        let gate = &Field::crossroads().gates[0];
        assert_eq!(arena.teams, 2);
        assert_eq!((arena.gate, arena.inward), (gate.area, 0.0));
        assert_eq!(team.len(), 2);
        assert!(matches!(team[0].status, FriendStatus::Active { energy, .. } if energy > 0.0));
        assert_eq!(team[1].status, FriendStatus::Waiting { deploys_on: 2 });
        assert_eq!(team[1].pad, gate.pads[1]);
    }

    /// N7: the simulation entry point validates the field. Crossroads with
    /// two obstacles sharing a number is not a valid field.
    #[test]
    fn n7_an_invalid_field_is_refused_at_setup() {
        let mut f = Field::crossroads();
        f.obstacles[1].number = f.obstacles[0].number;
        let r = Segment::new(
            Rules::ref6(),
            f,
            vec![
                entry(1, 1, || Box::new(Still)),
                entry(2, 1, || Box::new(Still)),
            ],
            7,
        );
        assert!(matches!(r, Err(SetupError::Field(_))), "{:?}", r.err());
    }

    /// N8: the replay hash covers controller state. Two programs whose
    /// units do the same thing but remember different things must not hash
    /// alike.
    #[test]
    fn n8_the_hash_covers_controller_state() {
        struct Counting(u64);
        impl Controller for Counting {
            fn command(&mut self, _: &View) -> MoveCommand {
                self.0 += 1;
                MoveCommand::default()
            }
            fn replay_state(&self) -> Vec<u64> {
                vec![self.0]
            }
        }
        let run = |make: fn() -> Box<dyn Controller>| {
            let mut s = Segment::new(
                Rules::ref6(),
                Field::crossroads(),
                vec![entry(1, 1, make), entry(2, 1, make)],
                7,
            )
            .unwrap();
            for _ in 0..3 {
                s.step();
            }
            s.state_hash()
        };
        assert_ne!(run(|| Box::new(Still)), run(|| Box::new(Counting(0))));
    }

    /// N5: team labels are local to the observer. Each team is label 0 in
    /// its own picture and its enemy is label 1, whichever gate it holds.
    #[test]
    fn team_labels_are_local_to_the_observer() {
        let mut s = Segment::new_unvalidated(
            no_protection(),
            close_quarters(),
            vec![
                entry(1, 1, || Box::new(Still)),
                entry(2, 1, || Box::new(Still)),
            ],
            3,
        )
        .unwrap();
        s.step();
        for gate in [1, 2] {
            let p = s.picture(gate).unwrap();
            assert_eq!(p.contacts[0].team, TeamLabel(1));
            assert_eq!(p.teams_seen, 1);
        }
    }

    /// P1 (cp4): any u32 gate number is valid. Gates numbered 65536 and
    /// u32::MAX build, deploy and play, in both gate-array orders.
    #[test]
    fn p1_large_gate_numbers_build_and_deploy() {
        let mut results = Vec::new();
        for reverse in [false, true] {
            let mut f = Field::crossroads();
            f.gates[0].number = 65536;
            f.gates[1].number = u32::MAX;
            if reverse {
                f.gates.reverse();
            }
            let mut s = Segment::new(
                Rules::ref6(),
                f,
                vec![
                    entry(65536, 2, || Box::new(Forward(1.0))),
                    entry(u32::MAX, 2, || Box::new(Forward(1.0))),
                ],
                7,
            )
            .unwrap();
            for _ in 0..5 {
                s.step();
            }
            assert_eq!(s.units().len(), 4);
            results.push((s.units(), s.teams(), s.state_hash()));
        }
        assert_eq!(results[0], results[1]);
    }
}
