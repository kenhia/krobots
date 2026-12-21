//! One segment: the tick, the controller interface, seeds and the replay
//! hash (ruleset v10 §10.1, §10.3; ref-9 §6), and its score and end
//! (ruleset v10 §9).
//!
//! **Before tick 0** each team's picture receives its starting survey
//! (ruleset v9 §2, ref-8 §2.2): the static obstacle blocks visible from its
//! gate area's centre within the survey radius.
//!
//! **The tick** (ruleset §10.1 [agreed], T1). Step 1 deploys the units
//! due this tick, completes due reboots, lapses protection due at its start
//! and recharges energy. Step 2 builds one snapshot of the whole field
//! *after every team's step 1* and makes every team's observations from it,
//! once, so no team's deployment can be seen or missed because of the order
//! teams are held in; in the same step each team receives the firing
//! reveals and hit reports recorded on the previous tick (ruleset v10
//! §6.1 [council]) and, on a scheduled tick, the arena broadcast made from
//! the same snapshot (ruleset v10 §9.3 [council]), in that order: combat
//! observations, ordinary sensing and its labels, the broadcast and any
//! labels it introduces. Step 3 runs each active unit's controller on that
//! snapshot and collects every command; a stunned or disabled unit's
//! controller does not run (ruleset §4 v9 [council]). Step 4 resolves all
//! movement together (stunned units stand still and block, disabled
//! markers block nothing) and lapses protection for units whose centre left
//! their gate. Step 5 takes each unit's firing requests in its order
//! (ref-9 §4.9), answering each with a [`FireResult`] its controller is
//! given on its next call (once firing has closed, every well-formed
//! request is refused with [`Refusal::FiringClosed`]), and resolves against one snapshot of the
//! positions after movement and the life states at the start of the
//! combat phase both every accepted beam ([`crate::beam`]) and every lob
//! landing this tick ([`crate::lob`]); a lob accepted this tick is put in
//! the air and lands `flight` ticks later. Every accepted shot reveals its
//! launch to each opposing team with an active, unprotected unit within the
//! emitter's reveal radius (ruleset v10 §5.3 [council]). Step 6 adds up
//! each unit's hits, beams, lobs and scripted ones ([`Segment::script_hits`])
//! together, applies the state changes ([`crate::life`]), and scores every
//! target from its state before combat ([`crate::scoring`]): each valid
//! hit's share, stun and disable bonuses, and each beam foul's cost on its
//! own copy of the teammate; then every team's awards and deductions are
//! combined at once. Step 7 records this tick's reveals and a hit report
//! for every valid weapon hit, for delivery at the next observation step;
//! decides contention for every team together (ruleset v12 §9.6: a team
//! is in contention while it has a qualifying armed unit, see
//! [`Segment::contenders`]), closes firing when at most one team remains, and ends the segment at the tick limit or once firing
//! is closed and no lob is in flight, paying the last-team-standing bonus
//! if exactly one team is still in contention (ruleset v10 §9.6). It makes
//! no second sensing pass. [`Segment::tick`] is the number of ticks played.
//!
//! **Entry.** [`Segment::new`] checks the rules data, then the field
//! (ref-8 §9.1), before it builds anything, and admits entries
//! competitively: each must contain an armed unit (ruleset v12 §3.1).
//! [`Segment::diagnostic`] is the explicit diagnostic path for entirely
//! unarmed rosters; its result is never official.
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
//! later random outcome from a seed and a stable event identity: a beam's
//! accuracy draw is derived from (segment seed, purpose, launch tick,
//! firing unit, emitter) and nothing else (ref-8 §4.9 [council]).
//!
//! **Replay.** [`Segment::state_hash`] hashes the complete canonical engine
//! state, every team picture with its identity maps, and each controller's
//! own declared state ([`Controller::replay_state`]), and the scores,
//! scoring histories, closure, ending and metrics.
//!
//! **Scoring and metrics** are engine records: no controller or coach sees
//! a score (ruleset §6.2). A segment given scripted hits is unscored
//! ([`Segment::scored`], S12).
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

use crate::beam::{
    crossing_speed, first_contact, unit_draw, Contact, Footprint, BEAM_ACCURACY_PURPOSE,
};
use crate::catalogue::{BeamSpec, LobSpec};
use crate::contention::{armed, has_armed_unit, Admission};
use crate::deployment::{spawn, Protection, Schedule, ScheduleError};
use crate::field::Field;
#[cfg(test)]
use crate::geom::Rect;
use crate::geom::{Circle, Vec2};
use crate::hash::Fnv;
use crate::life::{Change, Life, Vitals};
use crate::lob::{aim_coordinate, impact, in_blast, launch_distance, scatter_draws};
use crate::metrics::{
    mark, AimContact, AimRecord, Annotation, Elimination, Metrics, StunEnd, StunRecord, Unarmed,
};
use crate::movement::{halt, recharge, resolve_movement, Body, MoveCommand, Surroundings};
use crate::roster::{BuiltRoster, Roster, RosterError};
use crate::scoring::{
    paid_to, ratio, survivor_bonus, Credit, Ledger, Resolution, ScoringRecord, Shares, Source,
    Target, TeamScore,
};
use crate::sensing::{
    sense_with, survey, BroadcastCell, FieldBlocks, FiringReveal, HitReport, PadState, Picture,
    SeenUnit, TeamId, TeamPicture, UnitUid, World,
};
use crate::unit::{Emitter, Rules, RulesProblem, UnitSpec};
use crate::validity::{check_field, FieldViolation};
use std::collections::{BTreeMap, BTreeSet};

pub use krobots_api::program::{
    Aim, Arena, Coach, CoachSetup, CoachView, Controller, FireRequest, FireResult, FriendStatus,
    FriendlyReport, Mechanics, OwnUnit, Refusal, RosterEntry, TeamProgram, UnitSetup, View,
};
pub use krobots_api::random::Draws;

use crate::orders::{
    check, default_order, hash_order, Order, OrderContext, OrderOutcome, OrderRecord, OrderRefusal,
};
use crate::random::{DrawRecord, NoStream, Role, Stream};
use crate::sensing::ContactId;
use crate::unit::UnitKind;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Fewest teams on a field (ruleset §1: two to five).
pub const MIN_TEAMS: usize = 2;
/// Most teams on a field.
pub const MAX_TEAMS: usize = 5;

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
    /// Competitive admission refused entries with no armed unit (ruleset
    /// v12 §3.1 [agreed]: "A competitive skirmish entry must contain at
    /// least one armed unit"). Every such entry's gate, in gate order, so
    /// the refusal does not depend on the order entries were listed in.
    /// [`Segment::diagnostic`] admits them.
    NoArmedUnit {
        /// The gates of the unarmed entries.
        gates: Vec<u32>,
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
    /// The roster as the team's programs know it (ruleset v11 §6.2, T2).
    entries: Vec<RosterEntry>,
    /// The team's coach, once built at the start of tick 0; `None` before
    /// then and for a team without one.
    coach: Option<Box<dyn Coach>>,
    /// The coach's private stream, with the coach.
    coach_stream: Option<Stream>,
    /// Each roster position's controller stream, deployed or not (ref-10
    /// §6: "Only draws advance a stream"; deployment, stun and reboot do
    /// not), `None` for a unit whose controller is not team code.
    streams: Vec<Option<Stream>>,
    /// Each roster position's standing order (ref-10 §6 T6), waiting,
    /// stunned and disabled units included.
    orders: Vec<Order>,
    /// Each roster position's pending order-refusal notice: the tick of the
    /// refusal.
    notices: Vec<Option<u32>>,
    /// Coach calls made, replacements accepted, and coach faults by reason
    /// (ref-10 §6 T14).
    coach_calls: u64,
    orders_accepted: u64,
    coach_faults: BTreeMap<OrderRefusal, u64>,
    /// The program's name and version, from its identification when the
    /// segment was set up; `None` if identification failed (ruleset v11
    /// §8, T15: results and failure reports read this, never the program).
    identity: Option<(String, String)>,
    /// The coach's last replay declaration ([`Coach::replay_state`]),
    /// collected after its construction and after each call.
    coach_declared: Vec<u64>,
}

struct Unit {
    uid: UnitUid,
    team: TeamId,
    roster_index: usize,
    body: Body,
    protection: Protection,
    vitals: Vitals,
    /// Per emitter, the first tick it is ready (ref-8 §4.9: a shot on `t`
    /// with cooldown `C` is ready again on `t + C`). Kept across stun and
    /// reboot, so cooldowns run while a unit is stunned.
    ready_on: Vec<u32>,
    /// Results of the firing requests its controller issued, not yet
    /// supplied to it (ruleset §6.2 v9 [council]); kept through a stun.
    pending: Vec<FireResult>,
    controller: Box<dyn Controller>,
    /// The controller's last replay declaration
    /// ([`Controller::replay_state`]), collected after its construction and
    /// after each execution; the state hash reads this, never the
    /// controller.
    declared: Vec<u64>,
    command_faults: u64,
    /// Controller executions: each is one `command` and one `fire` (T14).
    controller_calls: u64,
    /// Its unawarded value and contribution histories (ruleset §9.2).
    ledger: Ledger,
}

/// A hit applied in step 6 of its tick as though a weapon had landed it:
/// how tests and demonstrations exercise the unit life cycle (WI 5549)
/// before weapons exist, and a fixed input like a roster. A hit on a unit
/// that is not deployed has no effect (a waiting unit cannot be tagged,
/// ref-8 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScriptedHit {
    /// The tick it lands on.
    pub tick: u32,
    /// The target's gate number.
    pub gate: u32,
    /// The target's roster index.
    pub roster_index: usize,
    /// The weapon power: IP it removes.
    pub power: u32,
}

/// A change in a unit's life state, recorded for results, scoring (sprint
/// 003) and tests. Not shown to controllers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifeEvent {
    /// The tick it happened on.
    pub tick: u32,
    /// The unit's gate number.
    pub gate: u32,
    /// The unit's roster index.
    pub roster_index: usize,
    /// What happened.
    pub change: Change,
    /// Valid hits that caused it (zero for a reboot).
    pub valid_hits: u32,
}

impl LifeEvent {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.word(u64::from(self.gate));
        h.len(self.roster_index);
        h.word(match self.change {
            Change::Stunned => 0,
            Change::Disabled { from_active: false } => 1,
            Change::Disabled { from_active: true } => 2,
            Change::Rebooted => 3,
        });
        h.word(u64::from(self.valid_hits));
    }
}

/// The public mechanics as every team's programs receive them (ruleset v11
/// §6.2, T10, and its sprint 006 checkpoint 1 clarification H1 [council]):
/// "Publish catalogue chassis in chassis-identity order and catalogue
/// components in component-identity order, independently of their storage
/// order. Preserve roster deployment order and the declared order of
/// fitted components where that order has a rules meaning." So the rows
/// are sorted by identity; the Trooper's parts, whose order is its emitter
/// order, are left as declared. Built once, at segment construction, and
/// shared by every team.
pub(crate) fn published_mechanics(rules: &Rules) -> Mechanics {
    let mut catalogue = rules.catalogue.clone();
    catalogue.chassis.sort_by_key(|c| c.chassis);
    catalogue.components.sort_by_key(|c| c.id);
    Mechanics {
        catalogue,
        params: rules.params.clone(),
        movement: rules.movement.clone(),
    }
}

/// A firing result's word in the replay hash.
fn result_word(r: FireResult) -> u64 {
    match r {
        FireResult::Fired => 0,
        FireResult::Refused(r) => 1 + r as u64,
    }
}

/// One lob launched, for results, scoring (sprint 003) and tests. Not
/// shown to controllers. The impact point is fixed at launch from the
/// shot's own draws (ref-8 §4.6, §4.9), so it is the same whether it is
/// computed then or on landing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LobShot {
    /// The tick it was launched on.
    pub tick: u32,
    /// The tick it lands on: launch tick plus flight.
    pub lands_on: u32,
    /// The firing unit's gate.
    pub gate: u32,
    /// The firing unit's roster index.
    pub roster_index: usize,
    /// The emitter's number.
    pub emitter: usize,
    /// The firing unit's centre after movement on the launch tick.
    pub from: Vec2,
    /// The aim point, on the field boundary if it was within the
    /// tolerance of it (ref-8 §4.6 [council]).
    pub aim: Vec2,
    /// The launch distance scatter used: from the firing unit's centre to
    /// the aim point, set to a range limit if within the tolerance of it.
    pub launch_distance: f64,
    /// Where it lands after scatter; possibly off the field.
    pub impact: Vec2,
    /// IP a hit removes.
    pub power: u32,
    /// Blast radius in metres.
    pub blast_radius: f64,
}

impl LobShot {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.word(u64::from(self.lands_on));
        h.word(u64::from(self.gate));
        h.len(self.roster_index);
        h.len(self.emitter);
        h.vec(self.from);
        h.vec(self.aim);
        h.f(self.launch_distance);
        h.vec(self.impact);
        h.word(u64::from(self.power));
        h.f(self.blast_radius);
    }

    fn key(&self) -> (u32, u32, u32, usize, usize) {
        (
            self.lands_on,
            self.tick,
            self.gate,
            self.roster_index,
            self.emitter,
        )
    }
}

/// How a beam ended (ref-8 §4.5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BeamOutcome {
    /// It met nothing within range.
    Nothing,
    /// It met a static obstacle or a closed launch pad.
    Obstacle {
        /// Distance to the contact.
        distance: f64,
    },
    /// It met the field edge.
    Edge {
        /// Distance to the edge.
        distance: f64,
    },
    /// Footprints tied at the contact: no hit and no foul.
    Tie {
        /// Distance to the contact.
        distance: f64,
    },
    /// It met a blocking teammate: no roll, a beam foul (ruleset v9 §5.1).
    Foul {
        /// The teammate's roster index.
        roster_index: usize,
        /// Distance to the contact.
        distance: f64,
        /// The teammate was stunned and inside its grace, so a friendly lob
        /// would not have made a valid hit: the foul's deduction is zero.
        in_grace: bool,
    },
    /// It met an enemy and the roll missed.
    Miss {
        /// The enemy's gate.
        gate: u32,
        /// The enemy's roster index.
        roster_index: usize,
        /// Distance to the contact.
        distance: f64,
        /// The chance `p`.
        chance: f64,
        /// The draw `u`.
        draw: f64,
    },
    /// It met an enemy and the roll hit (`u < p`).
    Hit {
        /// The enemy's gate.
        gate: u32,
        /// The enemy's roster index.
        roster_index: usize,
        /// Distance to the contact.
        distance: f64,
        /// The chance `p`.
        chance: f64,
        /// The draw `u`.
        draw: f64,
    },
}

/// One beam fired, for results, scoring (sprint 003) and tests. Not shown
/// to controllers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamShot {
    /// The tick it was fired on.
    pub tick: u32,
    /// The firing unit's gate.
    pub gate: u32,
    /// The firing unit's roster index.
    pub roster_index: usize,
    /// The emitter's number.
    pub emitter: usize,
    /// The firing unit's centre after movement.
    pub from: Vec2,
    /// The commanded heading.
    pub heading: f64,
    /// What happened.
    pub outcome: BeamOutcome,
}

/// Which kind of emitter a hit came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weapon {
    /// A beam (ref-8 §4.5).
    Beam,
    /// A lob (ref-8 §4.6).
    Lob,
}

/// One weapon hit on a unit, valid or not, lethal or not (korg:5558 A2):
/// the engine-private record sprint 003 derives scoring and hit reports
/// from. Never shown to controllers. Scripted hits make no record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitRecord {
    /// The tick it landed on.
    pub tick: u32,
    /// The tick it was launched on (the same for a beam).
    pub launch_tick: u32,
    /// The weapon that landed it.
    pub weapon: Weapon,
    /// The firing unit's gate.
    pub firer_gate: u32,
    /// The firing unit's roster index.
    pub firer_roster_index: usize,
    /// The emitter's number.
    pub emitter: usize,
    /// The firing unit's centre at launch.
    pub launch_pos: Vec2,
    /// The target's gate.
    pub target_gate: u32,
    /// The target's roster index.
    pub target_roster_index: usize,
    /// The weapon's power.
    pub power: u32,
    /// Whether it was a valid hit (ruleset §4: a hit in stun grace is not).
    pub valid: bool,
    /// The target's life state at the start of the combat phase.
    pub target_life: Life,
}

/// The purpose word that derives each team's tie-break salt from the
/// segment seed (ruleset v9 §6.1 [council]).
const TIE_BREAK_PURPOSE: u64 = 0x7469_6562_7265_616b; // "tiebreak"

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
    /// Active, stunned or disabled.
    pub life: Life,
    /// Current integrity points.
    pub ip: u32,
    /// Reboots not yet used.
    pub reboots_left: u32,
    /// Controller faults: commands replaced because they were not finite
    /// (ref-7 §6, M6) and faulty firing requests (ref-9 §4.9).
    pub command_faults: u64,
    /// Controller executions (ref-10 §6 T14).
    pub controller_calls: u64,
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
    /// Program name, from its identification when the segment was set up;
    /// `None` if identification failed.
    pub program: Option<String>,
    /// Program version, likewise.
    pub version: Option<String>,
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
    /// Firing reveals delivered (ruleset v10 §5.3).
    pub reveals: usize,
    /// Hit reports delivered (ruleset v10 §5.3).
    pub hit_reports: usize,
    /// Arena broadcasts received (ruleset v10 §9.3).
    pub broadcasts: usize,
    /// Whether the team has a coach ("identifying the absence of a coach
    /// where applicable", ruleset v11 §10.3 T16).
    pub coached: bool,
    /// Coach calls made (ref-10 §6 T14).
    pub coach_calls: u64,
    /// Replacement orders accepted.
    pub orders_accepted: u64,
    /// Coach faults by refusal reason, reported apart from controller
    /// faults (ruleset v11 §10.3).
    pub coach_faults: BTreeMap<OrderRefusal, u64>,
}

/// Why a segment ended (ruleset v10 §9.6 [council]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndReason {
    /// The tick limit was reached.
    TickLimit,
    /// Firing had closed and no lobs remained in flight.
    FiringClosed,
}

/// How a segment ended, once it has.
#[derive(Clone, Debug, PartialEq)]
pub struct Ending {
    /// Why.
    pub reason: EndReason,
    /// The last tick played.
    pub last_tick: u32,
    /// The configured tick limit, recorded apart from the ticks played
    /// (ruleset v10 §10.3 [council]: "Record the configured segment tick
    /// limit separately from the number of ticks actually played").
    pub tick_limit: u32,
    /// The teams in contention at the end, by gate.
    pub contenders: Vec<u32>,
    /// The last-team-standing bonus, if one team alone was in contention:
    /// its gate and the amount (zero for no hostile credit).
    pub bonus: Option<(u32, Credit)>,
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
    /// Scripted hits not yet landed, in canonical order.
    scripted: Vec<ScriptedHit>,
    /// Every life event so far, in tick order and then by gate and roster.
    events: Vec<LifeEvent>,
    /// Every beam fired so far, by tick, then firing gate, roster and
    /// emitter.
    shots: Vec<BeamShot>,
    /// Every lob launched so far, by launch tick, then firing gate, roster
    /// and emitter.
    lobs: Vec<LobShot>,
    /// Lobs launched and not yet landed, by landing tick, then launch tick,
    /// firing gate, roster and emitter.
    in_flight: Vec<LobShot>,
    /// Every weapon hit so far: by tick, then firing gate, roster, emitter,
    /// launch tick, target gate and target roster.
    hits: Vec<HitRecord>,
    /// Whether any scripted hit was ever added: such a segment is a
    /// non-competitive simulation and its score is not official (S12).
    scripted_any: bool,
    /// Each team's score, by gate.
    scores: BTreeMap<u32, TeamScore>,
    /// The tick firing closed on, once it has (ruleset v10 §9.6).
    firing_closed: Option<u32>,
    /// How the segment ended, once it has.
    ending: Option<Ending>,
    /// The box-score metrics (ruleset v10 §9.5).
    metrics: Metrics,
    scoring: ScoringRecord,
    /// The public mechanics every team's programs receive: the rules data
    /// at its effective values (ruleset v11 §6.2, T10).
    mechanics: Mechanics,
    /// Whether tick 0's coach construction has happened.
    coaches_built: bool,
    /// Every replacement order a coach supplied, by tick, gate and roster
    /// position.
    order_records: Vec<OrderRecord>,
    /// Why the run failed, if it did (ruleset v11 §8, T15).
    failure: Option<Failure>,
    /// Set up through the diagnostic path ([`Segment::diagnostic`]): a
    /// non-competitive run that never produces an official result.
    diagnostic: bool,
    /// Builds the fixed scout controller: [`fixed_scout`], replaced only by
    /// tests that need a league failure.
    scout_factory: ScoutFactory,
}

/// How the simulator builds an XS spec scout's controller.
pub(crate) type ScoutFactory = fn(&UnitSetup) -> Box<dyn Controller>;

/// The league's fixed scout controller (ruleset v11 §3.2, T17).
fn fixed_scout(setup: &UnitSetup) -> Box<dyn Controller> {
    Box::new(krobots_scout::ScoutController::new(setup))
}

/// The program operation a failed run failed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operation {
    /// Identifying the team program (`name` and `version`), when the
    /// segment is set up.
    Identify,
    /// Building the coach, at the start of tick 0.
    BuildCoach,
    /// Building a unit's controller, on its deployment.
    BuildController,
    /// A coach call.
    Coach,
    /// A controller execution (`command` and `fire`).
    Controller,
    /// A coach's replay declaration ([`Coach::replay_state`]), after its
    /// construction or a call.
    DeclareCoach,
    /// A controller's replay declaration ([`Controller::replay_state`]),
    /// after its construction or an execution.
    DeclareController,
}

/// A failed simulation run (ruleset v11 §8, T15 [agreed]): "A failure to
/// construct a program, a panic during a program operation, or failure to
/// return from an operation is a failed simulation run. It supplies no
/// competitive result or placement. [...] Record the failure and, where
/// available, the program, operation, roster position and tick at which it
/// occurred." The tick it failed in is not played out: nothing from it
/// moves or fires.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    /// The tick.
    pub tick: u32,
    /// The team's gate number.
    pub gate: u32,
    /// The failed program's name: the team program's, if its
    /// identification succeeded, or the fixed scout controller's released
    /// version (`scout-1`) for a league failure.
    pub program: Option<String>,
    /// A league failure: the fixed scout controller failed, not team code
    /// (ruleset v12 §8 [council], sprint 007 checkpoint 1 ruling 3): "It is
    /// a league failure and incurs no team fault or penalty. The run
    /// supplies no competitive result or placement."
    pub league: bool,
    /// The operation.
    pub operation: Operation,
    /// The unit's roster position, for a controller.
    pub roster_index: Option<usize>,
    /// The panic message, if it had one.
    pub message: String,
}

/// Runs one program operation, turning a panic into its message.
fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<&str>()
            .map(|m| m.to_string())
            .or_else(|| e.downcast_ref::<String>().cloned())
            .unwrap_or_default()
    })
}

/// Whether a unit's controller is team code, and so has a private random
/// stream (ref-10 §6: "one private deterministic random stream to each
/// coach and each team-written unit controller"). Not
/// [`UnitKind::is_standard`]: the Trooper is standard hardware running
/// its team's controller (Astra, sprint 006 checkpoint 1). The XS spec
/// scout runs the league's fixed controller (ruleset v11 §3.2, T17), which
/// "uses no random stream" (ref-10 §6) and is never asked of the team's
/// factory.
fn runs_team_code(kind: UnitKind) -> bool {
    match kind {
        UnitKind::Custom | UnitKind::Trooper => true,
        UnitKind::Scout => false,
    }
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
        Self::build(
            rules,
            field,
            entries,
            competition_seed,
            true,
            Admission::Competitive,
        )
    }

    /// The explicit diagnostic path (ruleset v12 §3.1 [agreed]: "Entirely
    /// unarmed rosters remain available for non-competitive tests and
    /// demonstrations"; ref-11 §9.5 "Diagnostic roster"): as
    /// [`Segment::new`], with every rules, field and roster check, except
    /// that an entry need not contain an armed unit. The run is diagnostic
    /// whatever its rosters ([`Segment::is_diagnostic`]), so it never
    /// produces an official result ([`Segment::scored`] is false).
    pub fn diagnostic(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
    ) -> Result<Self, SetupError> {
        Self::build(
            rules,
            field,
            entries,
            competition_seed,
            true,
            Admission::Diagnostic,
        )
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
        Self::build(
            rules,
            field,
            entries,
            competition_seed,
            false,
            Admission::Competitive,
        )
    }

    /// As [`Segment::diagnostic`] without the field checks.
    #[cfg(test)]
    pub(crate) fn diagnostic_unvalidated(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
    ) -> Result<Self, SetupError> {
        Self::build(
            rules,
            field,
            entries,
            competition_seed,
            false,
            Admission::Diagnostic,
        )
    }

    fn build(
        rules: Rules,
        field: Field,
        entries: Vec<TeamEntry>,
        competition_seed: u64,
        validate: bool,
        admission: Admission,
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
            let entries = schedule
                .slots
                .iter()
                .map(|slot| RosterEntry {
                    roster_index: slot.index,
                    spec: roster.units[slot.index].clone(),
                    pad: slot.pad.centre,
                    deploys_on: slot.tick,
                })
                .collect();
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
                entries,
                coach: None,
                coach_stream: None,
                streams: Vec::new(),
                orders: Vec::new(),
                notices: Vec::new(),
                coach_calls: 0,
                orders_accepted: 0,
                coach_faults: BTreeMap::new(),
                identity: None,
                coach_declared: Vec::new(),
            });
        }
        // Competitive admission, once every roster has been built and
        // checked (ruleset v12 §3.1 [agreed]: "enforced when an entry is
        // admitted to a competitive segment, not when a roster is built").
        if admission == Admission::Competitive {
            let mut gates: Vec<u32> = teams
                .iter()
                .filter(|t| !has_armed_unit(&t.roster.units))
                .map(|t| t.id.0)
                .collect();
            if !gates.is_empty() {
                gates.sort_unstable();
                return Err(SetupError::NoArmedUnit { gates });
            }
        }
        let assignment: Vec<(u32, u64)> = teams.iter().map(|t| (t.id.0, t.entrant)).collect();
        let seed = segment_seed(competition_seed, &field.name, &assignment);
        let blocks = FieldBlocks::new(&field);
        // Identification is a program operation (ruleset v11 §8, T15): each
        // program is identified once, here, by gate, and the result is
        // cached for results and failure reports.
        let mut identify_failures: Vec<(u32, String)> = Vec::new();
        for team in &mut teams {
            let program = &team.program;
            match guarded(|| (program.name().to_string(), program.version().to_string())) {
                Ok(identity) => team.identity = Some(identity),
                Err(message) => identify_failures.push((team.id.0, message)),
            }
        }
        let gate_numbers: Vec<u32> = teams.iter().map(|t| t.id.0).collect();
        // Each team's picture: its own tie-break salt, then the starting
        // survey before step 1 of tick 0 (ref-8 §2.2), so the first coach
        // and controller calls already have it.
        for team in &mut teams {
            let salt = derive_seed(seed, &[TIE_BREAK_PURPOSE, u64::from(team.id.0)]);
            team.picture = TeamPicture::salted(team.id, salt);
            let origin = field.gates[team.gate_index].centre();
            survey(
                &field,
                &blocks,
                origin,
                rules.params.survey_radius,
                &mut team.picture,
            );
            team.view = team.picture.view();
            // Fresh standing orders and streams for the segment (ref-10 §6
            // T3, T6, T13).
            team.orders = team
                .entries
                .iter()
                .map(|e| default_order(e.spec.kind, e.pad))
                .collect();
            team.notices = vec![None; team.entries.len()];
            team.streams = team
                .entries
                .iter()
                .map(|e| {
                    runs_team_code(e.spec.kind)
                        .then(|| Stream::new(seed, team.entrant, Role::Controller(e.roster_index)))
                })
                .collect();
        }
        let mut segment = Self {
            units: Vec::new(),
            scripted: Vec::new(),
            events: Vec::new(),
            shots: Vec::new(),
            lobs: Vec::new(),
            in_flight: Vec::new(),
            hits: Vec::new(),
            scripted_any: false,
            scores: gate_numbers
                .iter()
                .map(|&g| (g, TeamScore::new(g)))
                .collect(),
            firing_closed: None,
            ending: None,
            metrics: Metrics {
                teams: gate_numbers
                    .iter()
                    .map(|&g| (g, Default::default()))
                    .collect(),
                // One line for every roster position from the start (F2).
                units: teams
                    .iter()
                    .flat_map(|t| {
                        (0..t.roster.units.len()).map(move |k| ((t.id.0, k), Default::default()))
                    })
                    .collect(),
                ..Metrics::default()
            },
            scoring: ScoringRecord::default(),
            mechanics: published_mechanics(&rules),
            coaches_built: false,
            order_records: Vec::new(),
            failure: None,
            diagnostic: admission == Admission::Diagnostic,
            scout_factory: fixed_scout,
            rules,
            field,
            blocks,
            gate_teams,
            seed,
            tick: 0,
            teams,
        };
        if let Some((gate, message)) = identify_failures.into_iter().min_by_key(|f| f.0) {
            segment.fail(gate, Operation::Identify, None, message);
        }
        Ok(segment)
    }

    /// The number of ticks played, which is the next tick to play. After an
    /// early end following tick 110 it is 111 (S11).
    pub fn tick(&self) -> u32 {
        self.tick
    }

    /// The segment's seed.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Whether the segment has ended (ruleset v10 §9.6 [council]): after
    /// the tick limit, or once firing has closed and no lob remains in
    /// flight.
    pub fn finished(&self) -> bool {
        self.ending.is_some()
            || self.failure.is_some()
            || self.tick >= self.rules.params.segment_ticks
    }

    /// Why the run failed, if it did. A failed run has no result.
    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    fn fail(
        &mut self,
        gate: u32,
        operation: Operation,
        roster_index: Option<usize>,
        message: String,
    ) {
        self.fail_as(gate, operation, roster_index, message, false);
    }

    /// Records the failure, against the team's program or, for a `league`
    /// failure, against the fixed scout controller's released version
    /// (ruleset v12 §8 [council]): "Record a failure of that controller
    /// against its released controller version, with the gate, roster
    /// position, operation and tick."
    fn fail_as(
        &mut self,
        gate: u32,
        operation: Operation,
        roster_index: Option<usize>,
        message: String,
        league: bool,
    ) {
        let program = if league {
            Some(krobots_scout::VERSION.to_string())
        } else {
            self.teams
                .iter()
                .find(|x| x.id.0 == gate)
                .and_then(|x| x.identity.as_ref().map(|(name, _)| name.clone()))
        };
        self.failure = Some(Failure {
            tick: self.tick,
            gate,
            program,
            league,
            operation,
            roster_index,
            message,
        });
    }

    /// How it ended, once it has.
    pub fn ending(&self) -> Option<&Ending> {
        self.ending.as_ref()
    }

    /// The tick firing closed on, if it has.
    pub fn firing_closed(&self) -> Option<u32> {
        self.firing_closed
    }

    /// Whether the score is official: no scripted hit was ever added (S12:
    /// "A segment containing scripted hits is a non-competitive simulation
    /// and must not produce an official score or placement result").
    /// A diagnostic run ([`Segment::diagnostic`]) is never official either
    /// (ruleset v12 §3.1 [agreed]).
    pub fn scored(&self) -> bool {
        !self.scripted_any && self.failure.is_none() && !self.diagnostic
    }

    /// Whether the segment was set up through the diagnostic path, which
    /// admits entirely unarmed rosters and produces no official result
    /// (ruleset v12 §3.1 [agreed]; ref-11 §9.5).
    pub fn is_diagnostic(&self) -> bool {
        self.diagnostic
    }

    /// Every team's score so far, by gate. Never shown to a controller or
    /// coach (ruleset §6.2).
    pub fn scores(&self) -> Vec<TeamScore> {
        self.scores.values().cloned().collect()
    }

    /// The box-score metrics so far.
    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }

    /// The scoring record so far: every contribution and foul deduction by
    /// source and target. For the result and replay tools only.
    pub fn scoring_record(&self) -> &ScoringRecord {
        &self.scoring
    }

    /// The configured tick limit (ruleset v10 §10.3 [council]), which may
    /// differ from the ticks played ([`Segment::tick`]).
    pub fn tick_limit(&self) -> u32 {
        self.rules.params.segment_ticks
    }

    /// The firing reveals and hit reports recorded for `gate` and not yet
    /// delivered: after the segment ends, those from its final tick, which
    /// no observation step ever delivers (§10.1). For the result and replay
    /// tools; a controller never sees them (checkpoint 2 review F9).
    pub fn pending_observations(&self, gate: u32) -> Option<(&[FiringReveal], &[HitReport])> {
        self.teams
            .iter()
            .find(|t| t.id.0 == gate)
            .map(|t| t.picture.pending_combat())
    }

    /// The gates of the teams in contention now, in gate order (ruleset
    /// v12 §9.6 [agreed]): "A team is in contention when it has at least one
    /// armed unit that is active, including protected, stunned with a
    /// scheduled reboot, or awaiting automatic deployment. [...] An unarmed
    /// unit in any state, a disabled unit, a coach and a lob in flight do
    /// not count." A stunned unit always has its reboot scheduled (it is
    /// stunned only with a reboot left), even when the reboot falls beyond
    /// the tick limit. A roster position not yet deployed is read from its
    /// built design's emitter list ([`armed`]).
    pub fn contenders(&self) -> Vec<u32> {
        let mut out: Vec<u32> = self
            .teams
            .iter()
            .filter(|team| self.in_contention(team))
            .map(|t| t.id.0)
            .collect();
        out.sort_unstable();
        out
    }

    /// Whether `team` has a qualifying armed unit (see
    /// [`Segment::contenders`]).
    fn in_contention(&self, team: &TeamRun) -> bool {
        team.roster.units.iter().enumerate().any(|(k, spec)| {
            armed(spec)
                && match self
                    .units
                    .iter()
                    .find(|u| u.team == team.id && u.roster_index == k)
                {
                    // Awaiting automatic deployment.
                    None => true,
                    // Active (protected or not) or stunned.
                    Some(u) => !u.vitals.is_disabled(),
                }
        })
    }

    /// A team's unarmed units still worth something, now (ruleset v12 §9.5
    /// [council]): unarmed roster positions waiting (at their full purchase
    /// price) or deployed and not disabled (at their ledger's remaining
    /// unawarded value).
    fn unarmed(&self, gate: u32) -> Unarmed {
        let team = self.team(TeamId(gate));
        let mut out = Unarmed::default();
        for (k, spec) in team.roster.units.iter().enumerate() {
            if armed(spec) {
                continue;
            }
            let value = match self
                .units
                .iter()
                .find(|u| u.team == team.id && u.roster_index == k)
            {
                None => Credit::from_integer(spec.price.into()),
                Some(u) if u.vitals.is_disabled() => continue,
                Some(u) => u.ledger.unawarded().clone(),
            };
            out.units += 1;
            out.value += value;
        }
        out
    }

    /// Whether a team eliminated on `t` was so with friendly involvement
    /// (ruleset v12 §9.5 [council]): a valid lob hit on `t`, fired by the
    /// team, on one of its own armed units that was disabled on `t`,
    /// whatever other hits it also took. Beam fouls are not hits and an
    /// invalid hit does not count; a team that never had an armed unit has
    /// none disabled, so it is false.
    fn friendly_elimination(&self, gate: u32, t: u32) -> bool {
        let team = self.team(TeamId(gate));
        self.hits.iter().any(|h| {
            h.tick == t
                && h.valid
                && h.weapon == Weapon::Lob
                && h.firer_gate == gate
                && h.target_gate == gate
                && armed(&team.roster.units[h.target_roster_index])
                && self.events.iter().any(|e| {
                    e.tick == t
                        && e.gate == gate
                        && e.roster_index == h.target_roster_index
                        && matches!(e.change, Change::Disabled { .. })
                })
        })
    }

    fn team(&self, id: TeamId) -> &TeamRun {
        self.teams.iter().find(|t| t.id == id).expect("known team")
    }

    /// Plays one tick.
    pub fn step(&mut self) {
        assert!(!self.finished(), "the segment is over");
        let t = self.tick;

        // Each segment's coaches are built fresh, before anything else
        // happens on tick 0 (ref-10 §6 T3 [council]). A team without one
        // makes no order changes and has no coach stream.
        if !self.coaches_built {
            self.coaches_built = true;
            let mut failures: Vec<(u32, Operation, String)> = Vec::new();
            for team in &mut self.teams {
                let setup = CoachSetup {
                    roster: &team.entries,
                    arena: &team.arena,
                    mechanics: &self.mechanics,
                };
                let program = &team.program;
                match guarded(|| program.coach(&setup)) {
                    Ok(coach) => {
                        // Its first replay declaration, straight after
                        // construction (T15).
                        if let Some(c) = &coach {
                            match guarded(|| c.replay_state()) {
                                Ok(state) => team.coach_declared = state,
                                Err(message) => {
                                    failures.push((team.id.0, Operation::DeclareCoach, message))
                                }
                            }
                        }
                        team.coach_stream = coach
                            .is_some()
                            .then(|| Stream::new(self.seed, team.entrant, Role::Coach));
                        team.coach = coach;
                    }
                    Err(message) => failures.push((team.id.0, Operation::BuildCoach, message)),
                }
            }
            if let Some((gate, operation, message)) = failures.into_iter().min_by_key(|f| f.0) {
                self.fail(gate, operation, None, message);
                return;
            }
        }
        let params = &self.rules.params;

        // Step 1: deploy, complete due reboots, lapse protection, recharge.
        // Every deploying unit's controller is built before any unit is
        // placed, so a failed construction leaves the tick unplayed.
        // Each failure: gate, roster position, operation, message, and
        // whether it is the fixed scout controller's (a league failure).
        let mut failures: Vec<(u32, usize, Operation, String, bool)> = Vec::new();
        let mut deployed: Vec<Unit> = Vec::new();
        let scout_factory = self.scout_factory;
        for team in &self.teams {
            // Set once this team's factory fails: "A failed factory is never
            // invoked again" (ruleset 8, K1), while the fixed scout
            // controller's constructions at this gate stay independent.
            let mut factory_failed = false;
            for slot in team.schedule.deploying_on(t) {
                let spec = &team.roster.units[slot.index];
                let setup = UnitSetup {
                    roster_index: slot.index,
                    spec,
                    roster: &team.entries,
                    arena: &team.arena,
                    mechanics: &self.mechanics,
                };
                // An XS spec scout's controller is the league's, built here
                // whatever the team program (T17: "The simulator selects and
                // constructs the fixed controller for every XS spec scout");
                // the team's factory is never asked for one. Both are
                // guarded: the fixed controller is a league program, "subject
                // to the same failed-run rules as team programs" (ruleset v12
                // §8 [council]).
                let league = !runs_team_code(spec.kind);
                if !league && factory_failed {
                    continue;
                }
                let built = if league {
                    guarded(|| scout_factory(&setup))
                } else {
                    guarded(|| team.program.controller(&setup))
                };
                let controller = match built {
                    Ok(c) => c,
                    Err(message) => {
                        failures.push((
                            team.id.0,
                            slot.index,
                            Operation::BuildController,
                            message,
                            league,
                        ));
                        if league {
                            // One scout's construction failing is not the
                            // team's factory failing: its other attempts in
                            // this phase are independent.
                            continue;
                        }
                        // A failed factory is never invoked again, not even
                        // for this team's next unit due on the same tick
                        // (ruleset 8, K1). Slots run in roster order, so
                        // this is the team's lowest failing factory call.
                        // The team's later scouts and other teams'
                        // factories are independent and still run.
                        factory_failed = true;
                        continue;
                    }
                };
                let declared = match guarded(|| controller.replay_state()) {
                    Ok(state) => state,
                    Err(message) => {
                        failures.push((
                            team.id.0,
                            slot.index,
                            Operation::DeclareController,
                            message,
                            league,
                        ));
                        continue;
                    }
                };
                deployed.push(Unit {
                    uid: unit_uid(team.id, slot.index),
                    team: team.id,
                    roster_index: slot.index,
                    body: spawn(spec, slot),
                    protection: Protection::new(t, params),
                    vitals: Vitals::new(spec),
                    // "An emitter's ready tick is initially its unit's
                    // deployment tick" (ref-8 §4.9 [council]).
                    ready_on: vec![t; spec.emitters.len()],
                    pending: Vec::new(),
                    controller,
                    declared,
                    command_faults: 0,
                    controller_calls: 0,
                    ledger: Ledger::new(spec.price, spec.ip),
                });
            }
        }
        if let Some((gate, k, operation, message, league)) =
            failures.into_iter().min_by_key(|f| (f.0, f.1))
        {
            self.fail_as(gate, operation, Some(k), message, league);
            return;
        }
        self.units.extend(deployed);
        let params = &self.rules.params;
        let teams = &self.teams;
        let spec_of = |u: &Unit| -> &UnitSpec {
            let team = teams.iter().find(|x| x.id == u.team).expect("known team");
            &team.roster.units[u.roster_index]
        };
        let mut events: Vec<LifeEvent> = Vec::new();
        for u in &mut self.units {
            let spec = spec_of(u);
            if let Some(change) = u.vitals.start_of_tick(t, spec) {
                // "It returns with the specified reboot IP and zero speed."
                // Heading, position, energy and controller state are kept.
                halt(&mut u.body);
                u.ledger.reboot(u.vitals.ip());
                events.push(LifeEvent {
                    tick: t,
                    gate: u.team.0,
                    roster_index: u.roster_index,
                    change,
                    valid_hits: 0,
                });
            }
            u.protection.start_of_tick(t);
            // Every deployed unit recharges: "A stunned unit keeps
            // recharging" (ruleset §4 [council]); a disabled one's energy is
            // never reported or used.
            u.body.energy = recharge(u.body.energy, spec.energy_capacity, spec.recharge);
        }

        // Step 2: one snapshot of every team's post-deployment state, then
        // every team's observations from it. Each unit is seen in its life
        // state: active (with the protected flag), stunned or disabled.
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
                    state: u.vitals.observed(u.protection.is_on()),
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
        // The previous tick's firing reveals and hit reports arrive in the
        // same step, whether or not any receiving unit is still active
        // (ruleset v10 §6.1 [council]).
        // A scheduled arena broadcast is made from the same state (ruleset
        // v10 §9.3): each team with an active or stunned unit, protected
        // units and stunned ones in grace included, and the distinct cells
        // holding those units' centres. "v10 [Ken]: Stunned units count as
        // well as active ones." Waiting units are not deployed yet and
        // disabled ones contribute nothing.
        let occupancy: Option<Vec<(TeamId, Vec<BroadcastCell>)>> =
            params.broadcasts_on(t).then(|| {
                let mut cells: BTreeMap<TeamId, BTreeSet<BroadcastCell>> = BTreeMap::new();
                for u in self.units.iter().filter(|u| !u.vitals.is_disabled()) {
                    cells.entry(u.team).or_default().insert(BroadcastCell::of(
                        u.body.pos,
                        self.field.width,
                        self.field.height,
                    ));
                }
                cells
                    .into_iter()
                    .map(|(team, c)| (team, c.into_iter().collect()))
                    .collect()
            });
        // Step 2's order (handoff 5569): the previous tick's combat
        // observations, ordinary sensing and its labels, the broadcast and
        // any labels it introduces (S15), then the controllers' view.
        for team in &mut self.teams {
            team.picture.deliver_combat();
            let wanting: BTreeSet<UnitUid> = self
                .units
                .iter()
                .filter(|u| {
                    u.team == team.id
                        && self
                            .metrics
                            .units
                            .get(&(u.team.0, u.roster_index))
                            .is_none_or(|m| m.first_contact.is_none())
                })
                .map(|u| u.uid)
                .collect();
            let observers = sense_with(&world, &mut team.picture, t, &wanting);
            for u in self.units.iter().filter(|u| observers.contains(&u.uid)) {
                self.metrics.unit(u.team.0, u.roster_index).first_contact = Some(t);
                let tally = self.metrics.team(u.team.0);
                tally.first_contact.get_or_insert(t);
                self.metrics.first_contact.get_or_insert(t);
            }
            if let Some(occupancy) = &occupancy {
                team.picture.receive_broadcast(t, occupancy);
            }
            team.picture.refresh_view(&mut team.view);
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
                        let unit = self
                            .units
                            .iter()
                            .find(|u| u.team == team.id && u.roster_index == slot.index);
                        let status = match unit {
                            None => FriendStatus::Waiting {
                                deploys_on: slot.tick,
                            },
                            Some(u) => match u.vitals.life() {
                                Life::Active => FriendStatus::Active {
                                    pos: u.body.pos,
                                    heading: u.body.heading,
                                    velocity: u.body.velocity,
                                    ip: u.vitals.ip(),
                                    energy: u.body.energy,
                                    protected: u.protection.is_on(),
                                    ready: u.ready_on.clone(),
                                },
                                Life::Stunned { .. } => FriendStatus::Stunned {
                                    returns_on: u
                                        .vitals
                                        .returns_on(&team.roster.units[u.roster_index])
                                        .expect("stunned"),
                                },
                                Life::Disabled { since } => FriendStatus::Disabled { since },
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

        // Step 3, first part: every coach due this tick, on the same
        // observations, whatever its units are doing (ruleset v11 §8, T1
        // [council]: "once on tick 0 and once every K ticks thereafter").
        // All coaches are called before any order is applied, and each
        // sees only its own team's inputs and the orders standing before
        // its call.
        if t.is_multiple_of(params.coach_period) {
            let mut supplied: Vec<(TeamId, Vec<Option<Order>>)> = Vec::new();
            let mut failures: Vec<(u32, Operation, String)> = Vec::new();
            for team in &mut self.teams {
                let Some(coach) = team.coach.as_mut() else {
                    continue;
                };
                let report = &reports
                    .iter()
                    .find(|(id, _)| *id == team.id)
                    .expect("known team")
                    .1;
                let view = CoachView {
                    tick: t,
                    team: report,
                    picture: &team.view,
                    arena: &team.arena,
                    roster: &team.entries,
                    mechanics: &self.mechanics,
                    orders: &team.orders,
                };
                let stream = team.coach_stream.as_mut().expect("a coach has a stream");
                let mut slots: Vec<Option<Order>> = vec![None; team.entries.len()];
                team.coach_calls += 1;
                match guarded(|| coach.orders(&view, &mut slots, &mut stream.lend(t))) {
                    // Its replay declaration, after the call and before any
                    // order is applied (T15).
                    Ok(()) => match guarded(|| coach.replay_state()) {
                        Ok(state) => {
                            team.coach_declared = state;
                            supplied.push((team.id, slots));
                        }
                        Err(message) => {
                            failures.push((team.id.0, Operation::DeclareCoach, message))
                        }
                    },
                    Err(message) => failures.push((team.id.0, Operation::Coach, message)),
                }
            }
            if let Some((gate, operation, message)) = failures.into_iter().min_by_key(|f| f.0) {
                self.fail(gate, operation, None, message);
                return;
            }
            self.apply_orders(t, supplied);
        }

        // Step 3, second part: every active unit's controller, on the same
        // observations and its resulting standing order. A pending
        // refusal notice is delivered now, once; streams are lent for the
        // call.
        let mut notices: BTreeMap<(TeamId, usize), Option<u32>> = BTreeMap::new();
        for team in &mut self.teams {
            for u in self
                .units
                .iter()
                .filter(|u| u.team == team.id && u.vitals.is_active())
            {
                notices.insert(
                    (u.team, u.roster_index),
                    team.notices[u.roster_index].take(),
                );
            }
        }
        let mut streams: BTreeMap<TeamId, Vec<Option<Stream>>> = self
            .teams
            .iter_mut()
            .map(|team| (team.id, std::mem::take(&mut team.streams)))
            .collect();
        let mut failures: Vec<(u32, usize, Operation, String, bool)> = Vec::new();
        let teams = &self.teams;
        let mut commands: Vec<Option<MoveCommand>> = Vec::with_capacity(self.units.len());
        let mut requests: Vec<Vec<FireRequest>> = Vec::with_capacity(self.units.len());
        for u in &mut self.units {
            // "A stunned or disabled unit's controller does not run."
            if !u.vitals.is_active() {
                commands.push(None);
                requests.push(Vec::new());
                continue;
            }
            let team = teams.iter().find(|x| x.id == u.team).expect("known team");
            // Supplied once: taken now, so a stunned unit (whose controller
            // does not run) keeps them until it returns.
            let results = std::mem::take(&mut u.pending);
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
                    ip: u.vitals.ip(),
                    pad: team.schedule.slots[u.roster_index].pad.centre,
                },
                spec: &team.roster.units[u.roster_index],
                team: report,
                picture: &team.view,
                arena: &team.arena,
                roster: &team.entries,
                mechanics: &self.mechanics,
                results: &results,
                order: &team.orders[u.roster_index],
                refused: notices[&(u.team, u.roster_index)],
            };
            let stream = streams.get_mut(&u.team).expect("known team")[u.roster_index].as_mut();
            let mut lent = stream.map(|s| s.lend(t));
            let mut none = NoStream;
            let draws: &mut dyn Draws = match lent.as_mut() {
                Some(l) => l,
                None => &mut none,
            };
            u.controller_calls += 1;
            let controller = &mut u.controller;
            // The movement portion, then the firing portion, from the same
            // view, standing order, notice and stream (T12).
            let outcome = guarded(|| {
                let c = controller.command(&view, draws);
                let f = controller.fire(&view, draws);
                (c, f)
            })
            .map_err(|message| (Operation::Controller, message))
            .and_then(|out| {
                // Its replay declaration, after the execution and before
                // its outputs are played (T15).
                guarded(|| controller.replay_state())
                    .map(|state| (out, state))
                    .map_err(|message| (Operation::DeclareController, message))
            });
            match outcome {
                Ok(((c, f), state)) => {
                    u.declared = state;
                    commands.push(Some(c));
                    requests.push(f);
                }
                Err((operation, message)) => {
                    let league = !runs_team_code(team.roster.units[u.roster_index].kind);
                    failures.push((u.team.0, u.roster_index, operation, message, league));
                    commands.push(None);
                    requests.push(Vec::new());
                }
            }
        }
        for team in &mut self.teams {
            team.streams = streams.remove(&team.id).expect("known team");
        }
        // A failed controller fails the run, and nothing from this tick is
        // played (T15: "its partially produced commands are not played").
        if let Some((gate, k, operation, message, league)) =
            failures.into_iter().min_by_key(|f| (f.0, f.1))
        {
            self.fail_as(gate, operation, Some(k), message, league);
            return;
        }

        // Step 4: all movement together, then protection for units that
        // left their gate. Active and stunned units are bodies (a stunned
        // one has no command, so it stands still and blocks); disabled
        // markers "block nothing" (ruleset §4 [council]) and do not move.
        let closed: Vec<Circle> = pads.iter().filter(|p| p.closed).map(|p| p.disc).collect();
        let env = Surroundings::of(&self.field, closed.clone());
        let movers: Vec<usize> = (0..self.units.len())
            .filter(|&i| !self.units[i].vitals.is_disabled())
            .collect();
        let mut bodies: Vec<Body> = movers.iter().map(|&i| self.units[i].body.clone()).collect();
        let mover_commands: Vec<Option<MoveCommand>> =
            movers.iter().map(|&i| commands[i]).collect();
        let outcomes = resolve_movement(&env, &mut bodies, &mover_commands);
        for ((&i, body), outcome) in movers.iter().zip(bodies).zip(outcomes) {
            let u = &mut self.units[i];
            u.body = body;
            if outcome.command_fault {
                u.command_faults += 1;
            }
            let team = self
                .teams
                .iter()
                .find(|x| x.id == u.team)
                .expect("known team");
            u.protection
                .after_movement(u.body.pos, &self.field.gates[team.gate_index]);
        }

        // Step 5: take each unit's requests, then resolve every accepted
        // beam against one snapshot: positions after movement, life states
        // at the start of the combat phase. Protected units and disabled
        // markers are not in it ("ignored", ref-8 §4.5 [council]); stunned
        // units are (ruleset §4 v9). No shot sees another's effect.
        let footprints: Vec<Footprint> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| !u.vitals.is_disabled() && !u.protection.is_on())
            .map(|(i, u)| Footprint {
                key: i,
                centre: u.body.pos,
                radius: u.body.radius,
            })
            .collect();
        // Who can receive a firing reveal: active, unprotected units, in
        // their positions and states after movement and before any combat
        // state changes (ruleset v10 §5.3 [council]). A stunned unit is a
        // footprint but receives nothing; one stunned or disabled in step 6
        // keeps what it received.
        let receivers: Vec<(TeamId, Vec2)> = self
            .units
            .iter()
            .filter(|u| u.vitals.is_active() && !u.protection.is_on())
            .map(|u| (u.team, u.body.pos))
            .collect();
        let mut reveals: Vec<(TeamId, FiringReveal)> = Vec::new();
        let mut shots: Vec<BeamShot> = Vec::new();
        // (target index, record with validity still to be decided)
        let mut weapon_hits: Vec<(usize, HitRecord)> = Vec::new();
        // Lobs landing this tick, against the same snapshot: every unit in
        // it whose centre is within the blast radius, the shooter and its
        // teammates included, whatever stands between (ruleset §5.2, ref-8
        // §4.6). The shooter's own state no longer matters: "The lob lands
        // even if its shooter is stunned or disabled meanwhile."
        let landed = self
            .in_flight
            .iter()
            .take_while(|l| l.lands_on == t)
            .count();
        let mut landing_lobs: Vec<Source> = Vec::new();
        for lob in self.in_flight.drain(..landed) {
            self.metrics.team(lob.gate).lobs_landed += 1;
            landing_lobs.push(Source {
                gate: lob.gate,
                roster_index: lob.roster_index,
                emitter: lob.emitter,
                launch_tick: lob.tick,
                weapon: Weapon::Lob,
            });
            for f in footprints
                .iter()
                .filter(|f| in_blast(lob.impact, lob.blast_radius, f.centre))
            {
                let target = &self.units[f.key];
                weapon_hits.push((
                    f.key,
                    HitRecord {
                        tick: t,
                        launch_tick: lob.tick,
                        weapon: Weapon::Lob,
                        firer_gate: lob.gate,
                        firer_roster_index: lob.roster_index,
                        emitter: lob.emitter,
                        launch_pos: lob.from,
                        target_gate: target.team.0,
                        target_roster_index: target.roster_index,
                        power: lob.power,
                        valid: false,
                        target_life: target.vitals.life(),
                    },
                ));
            }
        }
        let mut launched: Vec<LobShot> = Vec::new();
        // Beam fouls: (teammate index, the beam, its power).
        let mut fouls: Vec<(usize, Source, u32)> = Vec::new();
        let closed_now = self.firing_closed.is_some();
        for (i, reqs) in requests.into_iter().enumerate() {
            if reqs.is_empty() {
                continue;
            }
            let spec = spec_of_unit(&self.teams, &self.units[i]);
            let (accepted, results) =
                take_requests(&mut self.units[i], spec, reqs, t, &self.field, closed_now);
            let (gate, k) = (self.units[i].team.0, self.units[i].roster_index);
            let tally = self.metrics.team(gate);
            tally.requests += results.len() as u64;
            for r in &results {
                if let FireResult::Refused(why) = r {
                    *tally.refusals.entry(*why).or_insert(0) += 1;
                }
            }
            let unit = self.metrics.unit(gate, k);
            unit.requests += results.len() as u64;
            for r in &results {
                if let FireResult::Refused(why) = r {
                    *unit.refusals.entry(*why).or_insert(0) += 1;
                }
            }
            self.units[i].pending = results;
            let firer = &self.units[i];
            let others: Vec<Footprint> =
                footprints.iter().filter(|f| f.key != i).copied().collect();
            for shot in accepted {
                let radius = match &shot {
                    Accepted::Beam(_, _, b) => b.reveal_radius,
                    Accepted::Lob(_, _, _, l, _) => l.reveal_radius,
                };
                reveals.extend(
                    reveal_teams(firer.team, firer.body.pos, radius, &receivers)
                        .into_iter()
                        .map(|team| {
                            (
                                team,
                                FiringReveal {
                                    tick: t,
                                    pos: firer.body.pos,
                                },
                            )
                        }),
                );
                let (emitter, heading, beam) = match shot {
                    Accepted::Beam(emitter, heading, beam) => (emitter, heading, beam),
                    Accepted::Lob(emitter, aim, distance, lob, annotation) => {
                        let from = firer.body.pos;
                        // The aim against the team's step-2 picture (ref-9
                        // §9.6 [council]), before scatter.
                        let view = &self
                            .teams
                            .iter()
                            .find(|x| x.id == firer.team)
                            .expect("known team")
                            .view;
                        let near = |o: &&crate::sensing::Observation| {
                            !matches!(o.state, crate::sensing::UnitState::Disabled)
                                && in_blast(aim, lob.blast_radius, o.pos)
                        };
                        // Both flags independently: a launch may have a
                        // current and a stale contact at aim.
                        let class = AimRecord {
                            current: view.contacts.iter().filter(near).any(|o| o.tick == t),
                            stale: view.contacts.iter().filter(near).any(|o| o.tick < t),
                        };
                        let source = Source {
                            gate: firer.team.0,
                            roster_index: firer.roster_index,
                            emitter,
                            launch_tick: t,
                            weapon: Weapon::Lob,
                        };
                        self.metrics.aim.insert(source, class);
                        // The targeting annotation, against the same
                        // picture (ref-10 §9.6, T20 [council]). Recorded
                        // only: nothing below reads it.
                        let note = match annotation {
                            None => Annotation::Omitted,
                            Some(c) => match view.contacts.iter().find(|o| o.contact == c) {
                                None => Annotation::Unknown(c),
                                Some(o) => Annotation::Known {
                                    contact: c,
                                    current: o.tick == t,
                                    still: o.velocity.x == 0.0 && o.velocity.y == 0.0,
                                },
                            },
                        };
                        self.metrics.annotations.insert(source, note);
                        let (u, v) = scatter_draws(self.seed, t, firer.uid.0, emitter);
                        let fraction = self.rules.catalogue.lob_scatter_fraction;
                        launched.push(LobShot {
                            tick: t,
                            lands_on: t + lob.flight,
                            gate: firer.team.0,
                            roster_index: firer.roster_index,
                            emitter,
                            from,
                            aim,
                            launch_distance: distance,
                            impact: impact(aim, distance, fraction, u, v),
                            power: lob.power,
                            blast_radius: lob.blast_radius,
                        });
                        continue;
                    }
                };
                let dir = Vec2::from_heading(heading);
                let from = firer.body.pos;
                let contact = first_contact(from, dir, beam.range, &self.field, &closed, &others);
                let outcome = match contact {
                    Contact::Nothing => BeamOutcome::Nothing,
                    Contact::Obstacle { distance } => BeamOutcome::Obstacle { distance },
                    Contact::Edge { distance } => BeamOutcome::Edge { distance },
                    Contact::Tie { distance } => BeamOutcome::Tie { distance },
                    Contact::Unit { key, distance } => {
                        let target = &self.units[key];
                        let tspec = spec_of_unit(&self.teams, target);
                        if target.team == firer.team {
                            // "ends there without an accuracy roll. It
                            // records a beam foul even if the teammate is
                            // stunned" (ruleset §5.1 v9 [council]).
                            let in_grace = match target.vitals.life() {
                                Life::Stunned { since } => {
                                    t < since.saturating_add(tspec.stun_grace_ticks)
                                }
                                _ => false,
                            };
                            fouls.push((
                                key,
                                Source {
                                    gate: firer.team.0,
                                    roster_index: firer.roster_index,
                                    emitter,
                                    launch_tick: t,
                                    weapon: Weapon::Beam,
                                },
                                beam.power,
                            ));
                            BeamOutcome::Foul {
                                roster_index: target.roster_index,
                                distance,
                                in_grace,
                            }
                        } else {
                            let vt = crossing_speed(target.body.velocity, dir);
                            let chance = self.rules.catalogue.beam_accuracy.chance(
                                target.body.radius,
                                distance,
                                beam.range,
                                vt,
                            );
                            let draw = unit_draw(derive_seed(
                                self.seed,
                                &[
                                    BEAM_ACCURACY_PURPOSE,
                                    u64::from(t),
                                    firer.uid.0,
                                    emitter as u64,
                                ],
                            ));
                            let (gate, roster_index) = (target.team.0, target.roster_index);
                            if draw < chance {
                                weapon_hits.push((
                                    key,
                                    HitRecord {
                                        tick: t,
                                        launch_tick: t,
                                        weapon: Weapon::Beam,
                                        firer_gate: firer.team.0,
                                        firer_roster_index: firer.roster_index,
                                        emitter,
                                        launch_pos: from,
                                        target_gate: gate,
                                        target_roster_index: roster_index,
                                        power: beam.power,
                                        valid: false,
                                        target_life: target.vitals.life(),
                                    },
                                ));
                                BeamOutcome::Hit {
                                    gate,
                                    roster_index,
                                    distance,
                                    chance,
                                    draw,
                                }
                            } else {
                                BeamOutcome::Miss {
                                    gate,
                                    roster_index,
                                    distance,
                                    chance,
                                    draw,
                                }
                            }
                        }
                    }
                };
                shots.push(BeamShot {
                    tick: t,
                    gate: firer.team.0,
                    roster_index: firer.roster_index,
                    emitter,
                    from,
                    heading,
                    outcome,
                });
            }
        }
        shots.sort_by_key(|s| (s.gate, s.roster_index, s.emitter));
        for shot in &shots {
            let count = |b: &mut crate::metrics::BeamTally| match shot.outcome {
                BeamOutcome::Nothing => b.expired += 1,
                BeamOutcome::Obstacle { .. } => b.obstacle += 1,
                BeamOutcome::Edge { .. } => b.edge += 1,
                BeamOutcome::Tie { .. } => b.tie += 1,
                BeamOutcome::Foul { .. } => b.foul += 1,
                BeamOutcome::Miss { .. } => b.miss += 1,
                // Valid or not is settled in step 6.
                BeamOutcome::Hit { .. } => {}
            };
            count(&mut self.metrics.team(shot.gate).beams);
            count(&mut self.metrics.unit(shot.gate, shot.roster_index).beams);
        }
        self.shots.extend(shots);
        launched.sort_by_key(|l| (l.gate, l.roster_index, l.emitter));
        for l in &launched {
            let source = Source {
                gate: l.gate,
                roster_index: l.roster_index,
                emitter: l.emitter,
                launch_tick: l.tick,
                weapon: Weapon::Lob,
            };
            let aim = self.metrics.aim.get(&source).copied();
            self.metrics.unit(l.gate, l.roster_index).lobs_launched += 1;
            let tally = self.metrics.team(l.gate);
            tally.lobs_launched += 1;
            if let Some(aim) = aim {
                if aim.stale {
                    tally.blind.with_stale += 1;
                }
                match aim.class() {
                    AimContact::Current => tally.blind.current += 1,
                    AimContact::StaleOnly => {
                        tally.blind.stale_only += 1;
                        tally.blind.launches += 1;
                    }
                    AimContact::None => tally.blind.launches += 1,
                }
            }
        }
        self.lobs.extend(launched.iter().copied());
        self.in_flight.extend(launched);
        self.in_flight.sort_by_key(LobShot::key);
        weapon_hits.sort_by_key(|(_, h)| h.key());

        // Step 6: add up each unit's hits and apply the state changes, all
        // against the state at the start of the combat phase. Entering stun
        // or becoming disabled sets speed to zero (ref-8 §5).
        let landing: Vec<ScriptedHit> = self
            .scripted
            .iter()
            .filter(|h| h.tick == t)
            .copied()
            .collect();
        self.scripted.retain(|h| h.tick > t);
        let teams = &self.teams;
        let params = &self.rules.params;
        let mut records: Vec<HitRecord> = Vec::new();
        let shares = Shares::percent(params.hit_share_percent, params.stun_share_percent);
        let foul_factor = ratio(i64::from(params.beam_foul_percent), 100);
        // (target, resolution) and (beam, teammate, cost) for this tick,
        // combined after every target has been resolved from its pre-combat
        // state.
        let mut resolutions: Vec<(Target, Resolution)> = Vec::new();
        let mut foul_costs: Vec<(Source, Target, Credit)> = Vec::new();
        let mut stuns: Vec<StunRecord> = Vec::new();
        let mut stun_ends: Vec<(u32, usize, StunEnd)> = Vec::new();
        for (i, u) in self.units.iter_mut().enumerate() {
            let mut powers: Vec<u32> = landing
                .iter()
                .filter(|h| h.gate == u.team.0 && h.roster_index == u.roster_index)
                .map(|h| h.power)
                .collect();
            let scripted = powers.len();
            let mine: Vec<HitRecord> = weapon_hits
                .iter()
                .filter(|(k, _)| *k == i)
                .map(|(_, h)| *h)
                .collect();
            powers.extend(mine.iter().map(|h| h.power));
            let my_fouls: Vec<(Source, u32)> = fouls
                .iter()
                .filter(|(k, _, _)| *k == i)
                .map(|&(_, s, p)| (s, p))
                .collect();
            // A target with only beam fouls still needs its foul costs (S7).
            if powers.is_empty() && my_fouls.is_empty() {
                continue;
            }
            let team = teams.iter().find(|x| x.id == u.team).expect("known team");
            let spec = &team.roster.units[u.roster_index];
            let protected = u.protection.is_on();
            let (ip_before, life_before) = (u.vitals.ip(), u.vitals.life());
            // Each foul on its own copy of the teammate before combat: one
            // hypothetical friendly lob hit of the beam's power, every other
            // hit and foul excluded; the firing team's newly deducted shares
            // times the multiplier (ruleset v10 §9.2 [council]).
            for (source, power) in my_fouls {
                let mut vitals = u.vitals;
                let mut ledger = u.ledger.clone();
                let r = vitals.apply_hits(t, &[power], protected, spec);
                let valid: Vec<(Source, u32)> = if r.valid.first() == Some(&true) {
                    vec![(source, power)]
                } else {
                    Vec::new()
                };
                let hypo = ledger.resolve(ip_before, life_before, &valid, r.change, &shares);
                foul_costs.push((
                    source,
                    (u.team.0, u.roster_index),
                    paid_to(&hypo, source.gate) * &foul_factor,
                ));
            }
            if powers.is_empty() {
                continue;
            }
            let result = u.vitals.apply_hits(t, &powers, protected, spec);
            let mut valid: Vec<(Source, u32)> = Vec::new();
            for (k, mut h) in mine.into_iter().enumerate() {
                h.valid = result.valid[scripted + k];
                if h.valid {
                    valid.push((h.source(), h.power));
                }
                records.push(h);
            }
            let resolution =
                u.ledger
                    .resolve(ip_before, life_before, &valid, result.change, &shares);
            resolutions.push(((u.team.0, u.roster_index), resolution));
            match result.change {
                Some(Change::Stunned) => stuns.push(StunRecord {
                    tick: t,
                    gate: u.team.0,
                    roster_index: u.roster_index,
                    size: spec.size,
                    r1: spec.reboots.saturating_sub(params.base_reboots),
                    r2: spec.reboot_ticks != params.reboot_ticks,
                    beam: valid.iter().any(|(s, _)| s.weapon == Weapon::Beam),
                    lob: valid.iter().any(|(s, _)| s.weapon == Weapon::Lob),
                    friendly: valid.iter().any(|(s, _)| s.gate == u.team.0),
                    end: None,
                }),
                Some(Change::Disabled { from_active: false }) => {
                    stun_ends.push((u.team.0, u.roster_index, StunEnd::Disabled(t)));
                }
                _ => {}
            }
            if let Some(change) = result.change {
                halt(&mut u.body);
                events.push(LifeEvent {
                    tick: t,
                    gate: u.team.0,
                    roster_index: u.roster_index,
                    change,
                    valid_hits: result.valid.iter().filter(|&&v| v).count() as u32,
                });
            }
        }
        // Reboots (step 1) before state changes (step 6), each by gate and
        // roster position, so the log does not follow the engine's order.
        events.sort_by_key(|e| {
            (
                !matches!(e.change, Change::Rebooted),
                e.gate,
                e.roster_index,
            )
        });
        // Reboots this tick end their stuns.
        for e in &events {
            if e.change == Change::Rebooted {
                stun_ends.push((e.gate, e.roster_index, StunEnd::Rebooted(t)));
            }
        }
        for (gate, k, end) in stun_ends {
            if let Some(s) = self
                .metrics
                .stuns
                .iter_mut()
                .rev()
                .find(|s| s.gate == gate && s.roster_index == k && s.end.is_none())
            {
                s.end = Some(end);
            }
        }
        stuns.sort_by_key(|s| (s.gate, s.roster_index));
        self.metrics.stuns.extend(stuns);
        // "Disablement clears any undelivered order-refusal notice" (ref-10
        // §6 [council] (sprint 006 checkpoint 2, J6)); the refusal's record
        // stays.
        for e in &events {
            if matches!(e.change, Change::Disabled { .. }) {
                if let Some(team) = self.teams.iter_mut().find(|x| x.id.0 == e.gate) {
                    team.notices[e.roster_index] = None;
                }
            }
        }
        self.events.extend(events);
        records.sort_by_key(HitRecord::key);
        let first_elimination_pending = self.metrics.first_elimination.is_none();
        let gross_before: BTreeMap<u32, Credit> =
            self.scores.iter().map(|(g, s)| (*g, s.gross())).collect();
        self.combine(t, &records, &landing_lobs, resolutions, foul_costs);

        // Step 7: record this tick's combat observations for delivery at
        // the next observation step. Every valid weapon hit gives the hit
        // unit's team one report, friendly lob hits included; an invalid
        // hit, a foul, a miss and a scripted hit give none (ruleset v10
        // §5.3 [council]). Each team's records are put in canonical order
        // from their permitted fields alone (§10.3), so neither the engine's
        // hit order nor which receiver saw a shot can show through. Events
        // on the final tick stay pending: they are recorded for the result
        // and replay and cause no further observation step (§10.1).
        let reports: Vec<(TeamId, HitReport)> = records
            .iter()
            .filter(|h| h.valid)
            .map(|h| {
                (
                    TeamId(h.target_gate),
                    HitReport {
                        roster_index: h.target_roster_index,
                        impact_tick: h.tick,
                        launch_tick: h.launch_tick,
                        launch_pos: h.launch_pos,
                    },
                )
            })
            .collect();
        for team in &mut self.teams {
            team.picture
                .record_combat(&of_team(&reveals, team.id), &of_team(&reports, team.id));
        }
        self.hits.extend(records);

        // Contention, closure and the end, for all teams together once
        // every target's result is in (ruleset v12 §9.6 [agreed]: only a
        // qualifying armed unit keeps a team in contention, and firing
        // closes when at most one team remains, whatever the scores).
        let contenders = self.contenders();
        let eliminated: Vec<u32> = self
            .metrics
            .teams
            .iter()
            .filter(|(g, tally)| tally.eliminated_on.is_none() && !contenders.contains(g))
            .map(|(g, _)| *g)
            .collect();
        for gate in eliminated {
            let record = Elimination {
                tick: t,
                unarmed: self.unarmed(gate),
                friendly: self.friendly_elimination(gate, t),
            };
            self.metrics.team(gate).eliminated_on = Some(t);
            self.metrics.eliminations.insert(gate, record);
        }
        if first_elimination_pending && contenders.len() < self.teams.len() {
            self.metrics.first_elimination = Some(t);
            self.metrics.credit_at_first_elimination = self
                .scores
                .iter()
                .map(|(g, s)| {
                    let before = gross_before[g].clone();
                    let on = s.gross() - &before;
                    (*g, (before, on))
                })
                .collect();
        }
        if self.firing_closed.is_none() && contenders.len() <= 1 {
            self.firing_closed = Some(t);
        }
        let limit = t.saturating_add(1) >= self.rules.params.segment_ticks;
        let quiet = self.firing_closed.is_some() && self.in_flight.is_empty();
        if limit || quiet {
            self.metrics.unarmed_at_end = self
                .teams
                .iter()
                .map(|team| (team.id.0, self.unarmed(team.id.0)))
                .collect();
            let bonus = match contenders.as_slice() {
                [only] => {
                    let p = &self.rules.params;
                    let score = self.scores.get_mut(only).expect("known team");
                    score.bonus = survivor_bonus(p.team_budget, p.bonus_multiplier, &score.gross());
                    Some((*only, score.bonus.clone()))
                }
                _ => None,
            };
            self.ending = Some(Ending {
                reason: if limit {
                    EndReason::TickLimit
                } else {
                    EndReason::FiringClosed
                },
                last_tick: t,
                tick_limit: self.rules.params.segment_ticks,
                contenders,
                bonus,
            });
        }

        // The segment ends after its last tick. No second sensing pass (T1).
        self.tick += 1;
    }

    /// Applies the coaches' replacements (ref-10 §6 T4 to T7): each slot
    /// on its own, so one malformed replacement leaves the others
    /// effective. An accepted one becomes the standing order and clears a
    /// pending notice; a refused one keeps the standing order, records one
    /// coach fault and sets the notice to this tick. A disabled unit
    /// "receives no further notices", so no notice is set for one; an
    /// order for it is still checked and recorded, with no effect on play.
    fn apply_orders(&mut self, t: u32, supplied: Vec<(TeamId, Vec<Option<Order>>)>) {
        let mut records: Vec<OrderRecord> = Vec::new();
        for (id, slots) in supplied {
            let team = self
                .teams
                .iter_mut()
                .find(|x| x.id == id)
                .expect("known team");
            for (k, slot) in slots.into_iter().enumerate() {
                let Some(attempted) = slot else {
                    continue;
                };
                let disabled = self
                    .units
                    .iter()
                    .any(|u| u.team == id && u.roster_index == k && u.vitals.is_disabled());
                let cx = OrderContext {
                    kind: team.entries[k].spec.kind,
                    roster_len: team.entries.len(),
                    picture: &team.view,
                    width: self.field.width,
                    height: self.field.height,
                };
                let (order, outcome) = match check(&attempted, &cx) {
                    Ok(accepted) => {
                        team.orders[k] = accepted;
                        team.notices[k] = None;
                        team.orders_accepted += 1;
                        (accepted, OrderOutcome::Accepted)
                    }
                    Err((reason, invalid)) => {
                        *team.coach_faults.entry(reason).or_insert(0) += 1;
                        if !disabled {
                            team.notices[k] = Some(t);
                        }
                        (
                            attempted,
                            OrderOutcome::Refused {
                                reason,
                                invalid,
                                retained: team.orders[k],
                            },
                        )
                    }
                };
                records.push(OrderRecord {
                    tick: t,
                    gate: id.0,
                    roster_index: k,
                    order,
                    outcome,
                });
            }
        }
        records.sort_by_key(|r| (r.gate, r.roster_index));
        self.order_records.extend(records);
    }

    /// Every replacement order a coach has supplied, accepted or refused,
    /// by tick, gate and roster position. For the result, viewer and replay
    /// tools; never shown to a team.
    pub fn order_records(&self) -> &[OrderRecord] {
        &self.order_records
    }

    /// The standing orders of the team at `gate`, by roster position.
    pub fn standing_orders(&self, gate: u32) -> Option<&[Order]> {
        self.teams
            .iter()
            .find(|t| t.id.0 == gate)
            .map(|t| t.orders.as_slice())
    }

    /// The pending order-refusal notices of the team at `gate`, by roster
    /// position.
    pub fn pending_notices(&self, gate: u32) -> Option<&[Option<u32>]> {
        self.teams
            .iter()
            .find(|t| t.id.0 == gate)
            .map(|t| t.notices.as_slice())
    }

    /// Every draw any team program has made (ruleset v11 §10.3, Ken,
    /// 2026-12-19: "Record every draw a team program makes"), by tick, then
    /// entrant, program (coach first, then roster position) and draw
    /// number: an order that does not depend on the order programs were
    /// called in. For the result, viewer and replay tools; never shown to
    /// a team.
    pub fn draws(&self) -> Vec<DrawRecord> {
        let mut out: Vec<DrawRecord> = self
            .teams
            .iter()
            .flat_map(|t| t.coach_stream.iter().chain(t.streams.iter().flatten()))
            .flat_map(|s| s.log().iter().copied())
            .collect();
        out.sort();
        out
    }

    /// Each program's stream position, by entrant and program: how many
    /// draws it has made.
    pub fn stream_positions(&self) -> Vec<(u64, Role, u64)> {
        let mut out: Vec<(u64, Role, u64)> = self
            .teams
            .iter()
            .flat_map(|t| t.coach_stream.iter().chain(t.streams.iter().flatten()))
            .map(|s| (s.entrant(), s.role(), s.position()))
            .collect();
        out.sort();
        out
    }

    /// Every team's coach state ([`Coach::replay_state`]), by gate; `None`
    /// for a team without a coach.
    pub fn coach_states(&self) -> Vec<(u32, Option<Vec<u64>>)> {
        let mut v: Vec<&TeamRun> = self.teams.iter().collect();
        v.sort_by_key(|t| t.id);
        v.into_iter()
            .map(|t| (t.id.0, t.coach.as_ref().map(|_| t.coach_declared.clone())))
            .collect()
    }

    /// Step 6's scoring, combined for every team at once: signs each share
    /// (a share to the target's own team is a deduction), adds the foul
    /// costs, and records the tick's statistics.
    fn combine(
        &mut self,
        t: u32,
        records: &[HitRecord],
        landing_lobs: &[Source],
        resolutions: Vec<(Target, Resolution)>,
        foul_costs: Vec<(Source, Target, Credit)>,
    ) {
        let before: BTreeMap<u32, Credit> = self
            .scores
            .iter()
            .map(|(g, s)| (*g, s.net_of_combat()))
            .collect();
        for (target, r) in &resolutions {
            self.scoring.add(*target, r);
            for (source, q) in &r.removed {
                self.metrics.team(source.gate).ip_removed += q;
                self.metrics
                    .unit(source.gate, source.roster_index)
                    .ip_removed += q;
            }
            for p in &r.payouts {
                let friendly = p.source.gate == target.0;
                let score = self.scores.get_mut(&p.source.gate).expect("known team");
                if friendly {
                    score.friendly += &p.amount;
                } else {
                    *score.hostile.get_mut(&p.share).expect("every share") += &p.amount;
                }
                let blind = p.source.weapon == Weapon::Lob
                    && self
                        .metrics
                        .aim
                        .get(&p.source)
                        .is_some_and(|a| a.class() != AimContact::Current);
                let team = self.metrics.team(p.source.gate);
                let by_weapon = team.by_weapon.entry(p.source.weapon).or_default();
                if friendly {
                    by_weapon.friendly += &p.amount;
                } else {
                    by_weapon.hostile += &p.amount;
                }
                if blind {
                    if friendly {
                        team.blind.friendly_deductions += &p.amount;
                    } else {
                        team.blind.hostile_credit += &p.amount;
                    }
                }
                let unit = self.metrics.unit(p.source.gate, p.source.roster_index);
                if friendly {
                    unit.credit.friendly += &p.amount;
                } else {
                    unit.credit.hostile += &p.amount;
                }
            }
        }
        for (source, target, cost) in foul_costs {
            self.scoring.fouls.insert((source, target), cost.clone());
            self.scores.get_mut(&source.gate).expect("known team").fouls += &cost;
            let team = self.metrics.team(source.gate);
            team.by_weapon.entry(Weapon::Beam).or_default().fouls += &cost;
            self.metrics
                .unit(source.gate, source.roster_index)
                .credit
                .fouls += &cost;
        }
        let mut lobs_hit: BTreeSet<Source> = BTreeSet::new();
        for h in records {
            let friendly = h.firer_gate == h.target_gate;
            if !h.valid {
                let unit = (h.firer_gate, h.firer_roster_index);
                match h.weapon {
                    Weapon::Beam => {
                        self.metrics.team(h.firer_gate).beams.invalid += 1;
                        self.metrics.unit(unit.0, unit.1).beams.invalid += 1;
                    }
                    Weapon::Lob => {
                        self.metrics.team(h.firer_gate).lob_invalid_hits += 1;
                        self.metrics.unit(unit.0, unit.1).lob_invalid_hits += 1;
                    }
                }
                continue;
            }
            if h.weapon == Weapon::Lob {
                lobs_hit.insert(h.source());
            }
            let blind = h.weapon == Weapon::Lob
                && self
                    .metrics
                    .aim
                    .get(&h.source())
                    .is_some_and(|a| a.class() != AimContact::Current);
            let firer = self.metrics.team(h.firer_gate);
            match h.weapon {
                Weapon::Beam => firer.beams.valid += 1,
                Weapon::Lob => firer.lob_valid_hits += 1,
            }
            if friendly {
                firer.friendly_hits += 1;
            } else {
                firer.hostile_hits += 1;
                mark(&mut firer.tags_inflicted, t);
                if blind {
                    firer.blind.valid_hostile_hits += 1;
                }
            }
            let shooter = self.metrics.unit(h.firer_gate, h.firer_roster_index);
            shooter.valid_hits += 1;
            match h.weapon {
                Weapon::Beam => shooter.beams.valid += 1,
                Weapon::Lob => shooter.lob_valid_hits += 1,
            }
            if friendly {
                shooter.friendly_hits += 1;
            } else {
                shooter.hostile_hits += 1;
                mark(&mut shooter.tags_inflicted, t);
            }
            let target = self.metrics.team(h.target_gate);
            target.hits_received += 1;
            if !friendly {
                mark(&mut target.tags_received, t);
            }
            let struck = self.metrics.unit(h.target_gate, h.target_roster_index);
            struck.hits_received += 1;
            if !friendly {
                mark(&mut struck.tags_received, t);
            }
        }
        for lob in landing_lobs.iter().filter(|l| lobs_hit.contains(l)) {
            self.metrics.team(lob.gate).lobs_with_valid_hit += 1;
        }
        let changed = self
            .scores
            .iter()
            .any(|(g, s)| s.net_of_combat() != before[g]);
        if changed {
            self.metrics.last_score_change = Some(t);
        }
    }

    /// Adds scripted hits (see [`ScriptedHit`]). They may be given in any
    /// order; a hit for a tick already played is ignored.
    pub fn script_hits(&mut self, hits: impl IntoIterator<Item = ScriptedHit>) {
        let t = self.tick;
        let before = self.scripted.len();
        self.scripted
            .extend(hits.into_iter().filter(|h| h.tick >= t));
        self.scripted_any |= self.scripted.len() > before;
        self.scripted.sort();
    }

    /// Every life event so far: by tick; within a tick, reboots first, then
    /// by gate number and roster position.
    pub fn events(&self) -> &[LifeEvent] {
        &self.events
    }

    /// Every beam fired so far: by tick, then firing gate, roster position
    /// and emitter.
    pub fn shots(&self) -> &[BeamShot] {
        &self.shots
    }

    /// Every lob launched so far: by launch tick, then firing gate, roster
    /// position and emitter.
    pub fn lobs(&self) -> &[LobShot] {
        &self.lobs
    }

    /// Lobs in the air: by landing tick, then launch tick, firing gate,
    /// roster position and emitter.
    pub fn in_flight(&self) -> &[LobShot] {
        &self.in_flight
    }

    /// Every weapon hit so far, valid or not (korg:5558 A2): by tick, then
    /// firing gate, roster position, emitter, launch tick, target gate and
    /// target roster position. One lob can hit several units, and lobs
    /// launched on different ticks can land together.
    pub fn hits(&self) -> &[HitRecord] {
        &self.hits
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
                life: u.vitals.life(),
                ip: u.vitals.ip(),
                reboots_left: u.vitals.reboots_left(),
                command_faults: u.command_faults,
                controller_calls: u.controller_calls,
            })
            .collect()
    }

    /// Every unit's controller state ([`Controller::replay_state`]),
    /// ordered as [`Segment::units`].
    pub fn controller_states(&self) -> Vec<Vec<u64>> {
        self.sorted_units()
            .into_iter()
            .map(|u| u.declared.clone())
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
                    program: t.identity.as_ref().map(|(n, _)| n.clone()),
                    version: t.identity.as_ref().map(|(_, v)| v.clone()),
                    roster_units: t.roster.units.len(),
                    deployed: self.units.iter().filter(|u| u.team == t.id).count(),
                    contacts: p.contacts.len(),
                    blocks: p.obstacles.iter().map(|o| o.blocks.len()).sum(),
                    gates: p.gates.len(),
                    pads: p.pads.len(),
                    reveals: p.reveals.len(),
                    hit_reports: p.hit_reports.len(),
                    broadcasts: p.broadcasts.len(),
                    coached: t.coach.is_some(),
                    coach_calls: t.coach_calls,
                    orders_accepted: t.orders_accepted,
                    coach_faults: t.coach_faults.clone(),
                }
            })
            .collect()
    }

    /// The controller-visible picture of the team at this gate.
    pub fn picture(&self, gate: u32) -> Option<&Picture> {
        self.teams.iter().find(|t| t.id.0 == gate).map(|t| &t.view)
    }

    /// A hash of the complete canonical state (N8): the tick and seed;
    /// every team with its entrant, roster size and whole picture (the
    /// starting survey's discoveries included), identity maps, salt and
    /// counters included; every unit's body, protection, life state, IP,
    /// reboots, faults and controller state; the scripted hits still to
    /// land and the life events so far. Variable-length parts carry their
    /// lengths. Storage order (of teams, units, gates, obstacles) is not
    /// state and is not hashed.
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv::new();
        h.word(u64::from(self.tick));
        // The configured limit, which sets the broadcast schedule and can
        // change play (ruleset v10 §10.3 [council]), and the coach period
        // (v11 T16).
        h.word(u64::from(self.rules.params.segment_ticks));
        h.word(u64::from(self.rules.params.coach_period));
        h.word(u64::from(self.coaches_built));
        h.word(self.seed);
        let mut teams: Vec<&TeamRun> = self.teams.iter().collect();
        teams.sort_by_key(|t| t.id);
        h.len(teams.len());
        for t in teams {
            h.word(u64::from(t.id.0));
            h.word(t.entrant);
            h.len(t.roster.units.len());
            t.picture.hash_into(&mut h);
            // The coach, its stream and calls, every standing order and
            // pending notice, and every controller stream by roster
            // position, deployed or not (ruleset v11 §10.3, T16 and the
            // refusal-notice and random-stream amendments).
            match &t.identity {
                None => h.word(0),
                Some((name, version)) => {
                    h.word(1);
                    h.text(name);
                    h.text(version);
                }
            }
            match &t.coach {
                None => h.word(0),
                Some(_) => {
                    h.word(1);
                    h.len(t.coach_declared.len());
                    t.coach_declared.iter().for_each(|&w| h.word(w));
                }
            }
            h.word(t.coach_calls);
            h.word(t.orders_accepted);
            h.len(t.coach_faults.len());
            for (why, n) in &t.coach_faults {
                h.word(*why as u64);
                h.word(*n);
            }
            h.len(t.orders.len());
            t.orders.iter().for_each(|o| hash_order(&mut h, o));
            h.len(t.notices.len());
            for n in &t.notices {
                match n {
                    None => h.word(0),
                    Some(tick) => {
                        h.word(1);
                        h.word(u64::from(*tick));
                    }
                }
            }
        }
        // Every stream, by entrant and then program (coach first, then
        // roster position), with its complete draw history (ruleset v11
        // §10.3 [council] (sprint 006 checkpoint 2, J2): "Deterministic
        // replay comparison includes the complete team-program draw
        // record, including the tick and the kind of value returned").
        let mut streams: Vec<&Stream> = self
            .teams
            .iter()
            .flat_map(|t| t.coach_stream.iter().chain(t.streams.iter().flatten()))
            .collect();
        streams.sort_by_key(|s| (s.entrant(), s.role()));
        h.len(streams.len());
        streams.into_iter().for_each(|st| hash_stream(&mut h, st));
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
            u.vitals.hash_into(&mut h);
            h.len(u.ready_on.len());
            u.ready_on.iter().for_each(|&r| h.word(u64::from(r)));
            h.len(u.pending.len());
            u.pending.iter().for_each(|r| h.word(result_word(*r)));
            h.word(u.command_faults);
            h.word(u.controller_calls);
            h.len(u.declared.len());
            u.declared.iter().for_each(|&w| h.word(w));
            u.ledger.hash_into(&mut h);
        }
        h.len(self.scripted.len());
        for hit in &self.scripted {
            h.word(u64::from(hit.tick));
            h.word(u64::from(hit.gate));
            h.len(hit.roster_index);
            h.word(u64::from(hit.power));
        }
        h.len(self.events.len());
        for e in &self.events {
            e.hash_into(&mut h);
        }
        h.len(self.shots.len());
        for s in &self.shots {
            s.hash_into(&mut h);
        }
        h.len(self.lobs.len());
        for l in &self.lobs {
            l.hash_into(&mut h);
        }
        h.len(self.in_flight.len());
        for l in &self.in_flight {
            l.hash_into(&mut h);
        }
        h.len(self.hits.len());
        for r in &self.hits {
            r.hash_into(&mut h);
        }
        h.word(u64::from(self.scripted_any));
        h.word(u64::from(self.diagnostic));
        h.len(self.scores.len());
        self.scores.values().for_each(|s| s.hash_into(&mut h));
        match self.firing_closed {
            None => h.word(0),
            Some(t) => {
                h.word(1);
                h.word(u64::from(t));
            }
        }
        match &self.ending {
            None => h.word(0),
            Some(e) => {
                h.word(1 + e.reason as u64);
                h.word(u64::from(e.last_tick));
                h.word(u64::from(e.tick_limit));
                h.len(e.contenders.len());
                e.contenders.iter().for_each(|&g| h.word(u64::from(g)));
                match &e.bonus {
                    None => h.word(0),
                    Some((g, c)) => {
                        h.word(1);
                        h.word(u64::from(*g));
                        crate::scoring::hash_credit(&mut h, c);
                    }
                }
            }
        }
        self.metrics.hash_into(&mut h);
        self.scoring.hash_into(&mut h);
        h.len(self.order_records.len());
        self.order_records.iter().for_each(|r| r.hash_into(&mut h));
        match &self.failure {
            None => h.word(0),
            Some(f) => {
                h.word(1);
                h.word(u64::from(f.tick));
                h.word(u64::from(f.gate));
                h.word(f.operation as u64);
                h.word(f.roster_index.map_or(0, |k| k as u64 + 1));
            }
        }
        h.finish()
    }
}

/// A stream for the state hash: its identity, its position and the
/// digest of its whole draw history (number, tick, kind and word of every
/// draw, in draw order), kept as the draws are made.
fn hash_stream(h: &mut Fnv, s: &Stream) {
    h.word(s.entrant());
    match s.role() {
        Role::Coach => h.word(0),
        Role::Controller(k) => {
            h.word(1);
            h.len(k);
        }
    }
    h.word(s.position());
    h.word(s.history_digest());
}

/// A centre distance within this of a firing reveal radius counts as equal
/// to it (ref-9 §4.9 [council]: "A centre distance within `1e-9 m` of the
/// firing reveal radius is treated as equal to that radius").
pub const REVEAL_TOLERANCE: f64 = 1e-9;

/// The opposing teams a shot from `from` reveals itself to, by engine team
/// identity (ruleset v10 §5.3 [council]): each team other than the firing
/// one with at least one receiver whose centre is within `radius` of the
/// firing unit's centre, inclusively and within [`REVEAL_TOLERANCE`].
/// Sensors, obstacles, pads and other units make no difference. However
/// many of a team's units are in range, it is named once.
fn reveal_teams(
    firer: TeamId,
    from: Vec2,
    radius: f64,
    receivers: &[(TeamId, Vec2)],
) -> std::collections::BTreeSet<TeamId> {
    receivers
        .iter()
        .filter(|(team, pos)| *team != firer && pos.dist(from) <= radius + REVEAL_TOLERANCE)
        .map(|(team, _)| *team)
        .collect()
}

/// The records in `list` that belong to `team`, in list order.
fn of_team<T: Copy>(list: &[(TeamId, T)], team: TeamId) -> Vec<T> {
    list.iter()
        .filter(|(id, _)| *id == team)
        .map(|(_, r)| *r)
        .collect()
}

fn spec_of_unit<'a>(teams: &'a [TeamRun], u: &Unit) -> &'a UnitSpec {
    let team = teams.iter().find(|x| x.id == u.team).expect("known team");
    &team.roster.units[u.roster_index]
}

/// A firing request taken and accepted.
enum Accepted {
    /// Emitter, heading, beam.
    Beam(usize, f64, BeamSpec),
    /// Emitter, aim point, canonical launch distance, lob, and the
    /// request's targeting annotation (T20).
    Lob(usize, Vec2, f64, LobSpec, Option<ContactId>),
}

/// Takes one unit's firing requests in its order (ref-8 §4.9 [council]),
/// answering each with [`FireResult::Fired`] or the first [`Refusal`] that
/// applies, in the ruled order. Naming an existing emitter reserves it for
/// the tick before the remaining checks, even when the request is refused.
/// The first four refusals record a controller fault. A refusal spends
/// nothing and leaves the ready tick unchanged; an accepted shot spends its
/// energy and starts its cooldown at once, so the next request sees what is
/// left. A lob's aim is tested against the field (its boundary included)
/// and against the emitter's range from the unit's centre after movement.
fn take_requests(
    u: &mut Unit,
    spec: &UnitSpec,
    reqs: Vec<FireRequest>,
    t: u32,
    field: &Field,
    closed: bool,
) -> (Vec<Accepted>, Vec<FireResult>) {
    let mut named = vec![false; spec.emitters.len()];
    let mut out = Vec::new();
    let mut results = Vec::with_capacity(reqs.len());
    for r in reqs {
        let verdict = judge(u, spec, &mut named, r, t, field, closed);
        let result = match verdict {
            Ok(shot) => {
                let (energy, cooldown) = match &shot {
                    Accepted::Beam(_, _, b) => (b.energy, b.cooldown),
                    Accepted::Lob(_, _, _, l, _) => (l.energy, l.cooldown),
                };
                u.body.energy -= energy;
                u.ready_on[r.emitter] = t.saturating_add(cooldown);
                out.push(shot);
                FireResult::Fired
            }
            Err(why) => {
                if why.is_fault() {
                    u.command_faults += 1;
                }
                FireResult::Refused(why)
            }
        };
        results.push(result);
    }
    (out, results)
}

/// One request's verdict against the unit as the requests before it left
/// it, checking the reasons in the order ref-8 §4.9 [council] gives.
fn judge(
    u: &Unit,
    spec: &UnitSpec,
    named: &mut [bool],
    r: FireRequest,
    t: u32,
    field: &Field,
    closed: bool,
) -> Result<Accepted, Refusal> {
    let emitter = spec.emitters.get(r.emitter).ok_or(Refusal::NoSuchEmitter)?;
    if std::mem::replace(&mut named[r.emitter], true) {
        return Err(Refusal::Duplicate);
    }
    let shot = match (emitter, r.aim) {
        (Emitter::Beam(_, b), Aim::Heading(h)) => {
            if !h.is_finite() {
                return Err(Refusal::NonFiniteAim);
            }
            Accepted::Beam(r.emitter, h, *b)
        }
        (Emitter::Lob(_, l), Aim::Point(p)) => {
            if !(p.x.is_finite() && p.y.is_finite()) {
                return Err(Refusal::NonFiniteAim);
            }
            Accepted::Lob(r.emitter, p, 0.0, *l, r.target)
        }
        _ => return Err(Refusal::WrongAimKind),
    };
    if closed {
        return Err(Refusal::FiringClosed);
    }
    if u.protection.is_on() {
        return Err(Refusal::Protected);
    }
    if t < u.ready_on[r.emitter] {
        return Err(Refusal::NotReady);
    }
    let (shot, energy) = match shot {
        Accepted::Beam(_, _, b) => (shot, b.energy),
        Accepted::Lob(e, p, _, l, target) => {
            // "The field boundary is a legal aim point." The field first,
            // within the tolerance; then the distance to the resulting aim
            // point, within the tolerance of a limit (ref-8 §4.6
            // [council]).
            let (Some(x), Some(y)) = (
                aim_coordinate(p.x, field.width),
                aim_coordinate(p.y, field.height),
            ) else {
                return Err(Refusal::AimOffField);
            };
            let aim = Vec2::new(x, y);
            let Some(d) = launch_distance(u.body.pos.dist(aim), l.min_range, l.max_range) else {
                return Err(Refusal::AimOutOfRange);
            };
            (Accepted::Lob(e, aim, d, l, target), l.energy)
        }
    };
    if u.body.energy < energy {
        return Err(Refusal::NoEnergy);
    }
    Ok(shot)
}

impl BeamShot {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.word(u64::from(self.gate));
        h.len(self.roster_index);
        h.len(self.emitter);
        h.vec(self.from);
        h.f(self.heading);
        match self.outcome {
            BeamOutcome::Nothing => h.word(0),
            BeamOutcome::Obstacle { distance } => {
                h.word(1);
                h.f(distance);
            }
            BeamOutcome::Edge { distance } => {
                h.word(2);
                h.f(distance);
            }
            BeamOutcome::Tie { distance } => {
                h.word(3);
                h.f(distance);
            }
            BeamOutcome::Foul {
                roster_index,
                distance,
                in_grace,
            } => {
                h.word(4);
                h.len(roster_index);
                h.f(distance);
                h.word(u64::from(in_grace));
            }
            BeamOutcome::Miss {
                gate,
                roster_index,
                distance,
                chance,
                draw,
            }
            | BeamOutcome::Hit {
                gate,
                roster_index,
                distance,
                chance,
                draw,
            } => {
                h.word(if matches!(self.outcome, BeamOutcome::Hit { .. }) {
                    6
                } else {
                    5
                });
                h.word(u64::from(gate));
                h.len(roster_index);
                h.f(distance);
                h.f(chance);
                h.f(draw);
            }
        }
    }
}

impl HitRecord {
    /// The hit's scoring source.
    pub fn source(&self) -> Source {
        Source {
            gate: self.firer_gate,
            roster_index: self.firer_roster_index,
            emitter: self.emitter,
            launch_tick: self.launch_tick,
            weapon: self.weapon,
        }
    }

    /// The canonical order within a tick: firing gate, roster position,
    /// emitter, launch tick, target gate, target roster position (korg:5560
    /// carry-forward: one lob makes several records, and lobs launched on
    /// different ticks can land together).
    fn key(&self) -> (u32, usize, usize, u32, u32, usize) {
        (
            self.firer_gate,
            self.firer_roster_index,
            self.emitter,
            self.launch_tick,
            self.target_gate,
            self.target_roster_index,
        )
    }

    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.word(u64::from(self.launch_tick));
        h.word(self.weapon as u64);
        h.word(u64::from(self.firer_gate));
        h.len(self.firer_roster_index);
        h.len(self.emitter);
        h.vec(self.launch_pos);
        h.word(u64::from(self.target_gate));
        h.len(self.target_roster_index);
        h.word(u64::from(self.power));
        h.word(u64::from(self.valid));
        match self.target_life {
            Life::Active => h.word(0),
            Life::Stunned { since } => {
                h.word(1);
                h.word(u64::from(since));
            }
            Life::Disabled { since } => {
                h.word(2);
                h.word(u64::from(since));
            }
        }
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

mod spectator;
pub use spectator::PadSummary;

#[cfg(test)]
mod coach_tests;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod contention_tests;
#[cfg(test)]
mod firing_tests;
#[cfg(test)]
mod lob_tests;
#[cfg(test)]
mod program_tests;
#[cfg(test)]
mod reveal_tests;
#[cfg(test)]
mod scoring_tests;
#[cfg(test)]
mod scout_cases;
#[cfg(test)]
mod scout_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Gate, Inward};
    use crate::sensing::{ContactId, TeamLabel, UnitState};
    use crate::unit::UnitChoice;
    use std::cell::RefCell;
    use std::rc::Rc;

    pub(super) struct Still;
    impl Controller for Still {
        fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
            MoveCommand::default()
        }
    }

    struct Forward(f64);
    impl Controller for Forward {
        fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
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
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            (self.0)()
        }
    }

    pub(super) fn entry(gate: u32, units: usize, make: fn() -> Box<dyn Controller>) -> TeamEntry {
        entry_with(gate, units, Box::new(Program(make)))
    }

    pub(super) fn entry_with(gate: u32, units: usize, program: Box<dyn TeamProgram>) -> TeamEntry {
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

    pub(super) fn no_protection() -> Rules {
        let mut rules = Rules::ref9();
        rules.params.protection_ticks = 0;
        rules
    }

    #[test]
    fn broken_rules_are_refused_before_anything_is_built() {
        let mut rules = Rules::ref9();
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
        let r = Segment::new(Rules::ref9(), f(), vec![entry(1, 1, still)], 0);
        assert!(matches!(r, Err(SetupError::TeamCount(1))));
        let r = Segment::new(
            Rules::ref9(),
            f(),
            vec![entry(1, 1, still), entry(9, 1, still)],
            0,
        );
        assert!(matches!(r, Err(SetupError::UnknownGate(9))));
        let r = Segment::new(
            Rules::ref9(),
            f(),
            vec![entry(1, 1, still), entry(1, 1, still)],
            0,
        );
        assert!(matches!(r, Err(SetupError::DuplicateGate(1))));
        let mut twin = entry(2, 1, still);
        twin.entrant = 101;
        let r = Segment::new(Rules::ref9(), f(), vec![entry(1, 1, still), twin], 0);
        assert!(matches!(r, Err(SetupError::DuplicateEntrant(101))));
        let r = Segment::new_unvalidated(
            Rules::ref9(),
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
        fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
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
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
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
        let mut rules = Rules::ref9();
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
            Rules::ref9(),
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
            fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
                MoveCommand {
                    target_speed: f64::NAN,
                    turn: 0.0,
                }
            }
        }
        let mut s = Segment::new(
            Rules::ref9(),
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
            fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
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
            fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
                Box::new(Look(self.0.clone()))
            }
        }
        let seen: Seen = Rc::default();
        let mut s = Segment::new(
            Rules::ref9(),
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
            Rules::ref9(),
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
            fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
                self.0 += 1;
                MoveCommand::default()
            }
            fn replay_state(&self) -> Vec<u64> {
                vec![self.0]
            }
        }
        let run = |make: fn() -> Box<dyn Controller>| {
            let mut s = Segment::new(
                Rules::ref9(),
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
                Rules::ref9(),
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

    // ------------------------------------------------- sprint 002, WI 5548

    /// What a unit's controller saw of its picture's obstacles on tick 0.
    type Blocks = Rc<RefCell<Vec<(u32, usize)>>>;
    struct BlockCounter(Blocks);
    impl Controller for BlockCounter {
        fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
            let n = view.picture.obstacles.iter().map(|o| o.blocks.len()).sum();
            self.0.borrow_mut().push((view.tick, n));
            MoveCommand::default()
        }
    }
    struct Counting(Blocks);
    impl TeamProgram for Counting {
        fn name(&self) -> &str {
            "counting"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(BlockCounter(self.0.clone()))
        }
    }

    /// ref-8 §2.2 [council]: "The survey initializes the team's permanent
    /// obstacle discoveries before step 1 of tick 0." The first controller
    /// call, on tick 0, already has the three blocks of circle 8 (gate 1)
    /// and the five of the wall (gate 3), although every unit is protected
    /// and cannot sense.
    #[test]
    fn the_survey_is_in_the_picture_before_the_first_controller_call() {
        for (gate, other, want) in [(1u32, 2u32, 3usize), (3, 1, 5)] {
            let log = Blocks::default();
            let s = {
                let mut s = Segment::new(
                    Rules::ref9(),
                    Field::crossroads(),
                    vec![
                        entry_with(gate, 1, Box::new(Counting(log.clone()))),
                        entry(other, 1, || Box::new(Still)),
                    ],
                    3,
                )
                .unwrap();
                s.step();
                s
            };
            assert_eq!(log.borrow()[0], (0, want), "gate {gate}");
            assert!(s.units().iter().all(|u| u.protected));
            let p = s.picture(gate).unwrap();
            assert_eq!(p.obstacles.len(), 1);
            assert!(p.contacts.is_empty() && p.gates.is_empty());
        }
    }

    /// ref-8 §2.2: "The result does not depend on the roster, on the other
    /// teams' gate assignments or on the order of the field's arrays." Gate
    /// 1's opening picture is the same with one unit or two, against gate 2
    /// or gate 3, and with the gate and obstacle arrays reversed.
    #[test]
    fn the_survey_ignores_roster_opponents_and_array_order() {
        let opening = |units: usize, other: u32, reverse: bool| {
            let mut f = Field::crossroads();
            if reverse {
                f.gates.reverse();
                f.obstacles.reverse();
            }
            let s = Segment::new(
                Rules::ref9(),
                f,
                vec![
                    entry(1, units, || Box::new(Still)),
                    entry(other, 1, || Box::new(Still)),
                ],
                3,
            )
            .unwrap();
            s.picture(1).unwrap().clone()
        };
        let first = opening(1, 2, false);
        assert_eq!(first.obstacles[0].blocks.len(), 3);
        for (units, other, reverse) in [(2, 2, false), (1, 3, false), (2, 3, true)] {
            assert_eq!(opening(units, other, reverse), first);
        }
    }

    /// WI 5548: "the survey is in the state hash". Two segments that
    /// differ only in the survey radius differ in their hash before a tick
    /// is played.
    #[test]
    fn the_survey_is_in_the_state_hash() {
        let hash = |radius: f64| {
            let mut rules = Rules::ref9();
            rules.params.survey_radius = radius;
            Segment::new(
                rules,
                Field::crossroads(),
                vec![
                    entry(1, 1, || Box::new(Still)),
                    entry(2, 1, || Box::new(Still)),
                ],
                3,
            )
            .unwrap()
            .state_hash()
        };
        assert_ne!(hash(200.0), hash(0.0));
        assert_eq!(hash(200.0), hash(200.0));
    }

    // ------------------------------------------------- sprint 002, WI 5549

    /// Two two-pad gates facing each other 35 m apart: each gate's pads are
    /// (x, 95) and (x, 125). Not a valid field: a synthetic scene.
    pub(super) fn duel() -> Field {
        Field {
            name: "duel".into(),
            width: 300.0,
            height: 220.0,
            gates: vec![
                Gate::with_cell_pads(1, rect(100.0, 80.0, 130.0, 140.0), Inward::PlusX, 30.0),
                Gate::with_cell_pads(2, rect(135.0, 80.0, 165.0, 140.0), Inward::MinusX, 30.0),
            ],
            obstacles: vec![],
        }
    }

    /// [`duel`] widened to 900 m with a one-pad gate 3 at its far east end,
    /// some 700 m from the duel: a team there stays in contention and out of
    /// every sensor, so a test can play on after the duel is decided (S12).
    pub(super) fn duel_and_bystander() -> Field {
        let mut f = duel();
        f.width = 900.0;
        f.gates.push(Gate::with_cell_pads(
            3,
            rect(840.0, 80.0, 870.0, 110.0),
            Inward::MinusX,
            30.0,
        ));
        f
    }

    /// Every unit deploys on tick 0 with no protection.
    pub(super) fn duel_rules() -> Rules {
        let mut rules = no_protection();
        rules.params.deployment_interval = 0;
        rules
    }

    /// One line of a controller's log: the tick, its own IP, its call
    /// count, and its team's reports.
    type Calls = Rc<RefCell<Vec<(u32, u32, u64, Vec<FriendStatus>)>>>;

    /// Drives at `speed`, remembers how often it ran, logs what it saw.
    struct Driver {
        log: Calls,
        speed: f64,
        calls: u64,
    }
    impl Controller for Driver {
        fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
            self.calls += 1;
            let team = view.team.iter().map(|r| r.status.clone()).collect();
            self.log
                .borrow_mut()
                .push((view.tick, view.me.ip, self.calls, team));
            MoveCommand {
                target_speed: self.speed,
                turn: 0.0,
            }
        }
        fn replay_state(&self) -> Vec<u64> {
            vec![self.calls]
        }
    }
    /// Unit `k` logs into `logs[k]` and drives at `speeds[k]`.
    struct Drivers(Vec<Calls>, Vec<f64>);
    impl TeamProgram for Drivers {
        fn name(&self) -> &str {
            "drivers"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
            let k = setup.roster_index;
            Box::new(Driver {
                log: self.0[k].clone(),
                speed: self.1[k],
                calls: 0,
            })
        }
    }

    pub(super) fn hit(tick: u32, gate: u32, roster_index: usize, power: u32) -> ScriptedHit {
        ScriptedHit {
            tick,
            gate,
            roster_index,
            power,
        }
    }

    /// The life cycle in a segment (WI 5549), quoting ruleset §4: the
    /// Trooper at gate 2, pad 0 (6 IP), is stunned on tick 5 by a scripted
    /// hit of its full IP; a hit on tick 30 lands in grace; it reboots on
    /// tick 155; a hit of 3 on tick 156 meets a unit with no reboot left.
    #[test]
    fn a_unit_is_stunned_reboots_and_is_disabled_in_a_segment() {
        let logs: Vec<Calls> = vec![Calls::default(), Calls::default()];
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![
                entry(1, 2, || Box::new(Still)),
                entry_with(2, 2, Box::new(Drivers(logs.clone(), vec![0.3, 0.0]))),
            ],
            3,
        )
        .unwrap();
        s.script_hits([hit(156, 2, 0, 3), hit(5, 2, 0, 6), hit(30, 2, 0, 6)]);
        let unit = |s: &Segment| s.units()[2];
        for _ in 0..6 {
            s.step();
        }
        // Stunned on tick 5: speed zero (ref-8 §5), IP 0, reboot kept.
        let at_stun = unit(&s);
        assert_eq!(at_stun.life, Life::Stunned { since: 5 });
        assert_eq!((at_stun.speed, at_stun.velocity), (0.0, Vec2::default()));
        assert_eq!((at_stun.ip, at_stun.reboots_left), (0, 1));
        for _ in 6..155 {
            s.step();
        }
        // The grace hit on tick 30 changed nothing (§4 v9 [council]).
        assert_eq!(unit(&s).life, Life::Stunned { since: 5 });
        // The stunned unit stood still throughout and kept recharging.
        assert_eq!(unit(&s).pos, at_stun.pos);
        assert_eq!(unit(&s).heading, at_stun.heading);
        s.step(); // tick 155: the reboot
        let back = unit(&s);
        assert_eq!(
            (back.life, back.ip, back.reboots_left),
            (Life::Active, 3, 0)
        );
        assert!(
            !back.protected,
            "a reboot receives no deployment protection"
        );
        // Energy across the stun: exact values in
        // `a_stunned_unit_recharges_and_the_reboot_keeps_its_energy`.
        s.step(); // tick 156: 3 IP, no reboot left
        assert_eq!(unit(&s).life, Life::Disabled { since: 156 });
        for _ in 157..170 {
            s.step();
        }

        // "A stunned or disabled unit's controller does not run." It ran
        // on ticks 0 to 5, again on the reboot tick 155 and on 156 (its
        // shot, had it one, would land in step 5 before the step-6 disable),
        // and never after; its private count carried over the reboot.
        let ran: Vec<(u32, u64)> = logs[0].borrow().iter().map(|l| (l.0, l.2)).collect();
        let want: Vec<(u32, u64)> = (0..6).chain([155, 156]).zip(1..).collect();
        assert_eq!(ran, want);
        // Its own view on the reboot tick shows the reboot IP.
        assert_eq!(logs[0].borrow()[6].1, 3);

        // The teammate's reports (ruleset v9 §6.2 [agreed]).
        let reports: Vec<(u32, FriendStatus)> = logs[1]
            .borrow()
            .iter()
            .map(|l| (l.0, l.3[0].clone()))
            .collect();
        assert!(matches!(reports[5].1, FriendStatus::Active { ip: 6, .. }));
        for (t, r) in &reports[6..155] {
            assert_eq!(*r, FriendStatus::Stunned { returns_on: 155 }, "tick {t}");
        }
        assert!(matches!(
            reports[155].1,
            FriendStatus::Active {
                ip: 3,
                protected: false,
                ..
            }
        ));
        for (t, r) in &reports[157..] {
            assert_eq!(*r, FriendStatus::Disabled { since: 156 }, "tick {t}");
        }

        // The enemy saw each state, and never more than the state.
        let enemy = |s: &Segment| s.picture(1).unwrap().contacts.clone();
        let c = enemy(&s);
        let it = c.iter().find(|o| o.state == UnitState::Disabled).unwrap();
        assert_eq!(it.tick, 169);

        assert_eq!(
            s.events(),
            &[
                LifeEvent {
                    tick: 5,
                    gate: 2,
                    roster_index: 0,
                    change: Change::Stunned,
                    valid_hits: 1
                },
                LifeEvent {
                    tick: 155,
                    gate: 2,
                    roster_index: 0,
                    change: Change::Rebooted,
                    valid_hits: 0
                },
                LifeEvent {
                    tick: 156,
                    gate: 2,
                    roster_index: 0,
                    change: Change::Disabled { from_active: true },
                    valid_hits: 1
                },
            ]
        );
    }

    /// Ruleset §4 [council]: "Active and stunned units block movement,
    /// vision and beams. [...] Disabled units stay visible as inactive
    /// markers but block nothing". Gate 1's front unit drives east at the
    /// enemy on pad (150, 95). Stunned on tick 5, that unit stops it; it
    /// is finished on tick 65, the first tick after grace (`5 + 60`), and
    /// from then on the marker is driven through. The enemy sees it
    /// stunned, then disabled.
    #[test]
    fn a_stunned_unit_blocks_and_a_disabled_marker_does_not() {
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![
                entry(1, 2, || Box::new(Forward(1.0))),
                entry(2, 2, || Box::new(Still)),
            ],
            3,
        )
        .unwrap();
        s.script_hits([hit(5, 2, 0, 6), hit(64, 2, 0, 1), hit(65, 2, 0, 1)]);
        for _ in 0..65 {
            s.step();
        }
        let me = s.units()[0];
        // Stopped by the stunned unit: centres 16 m apart (two M chassis).
        assert!((150.0 - me.pos.x - 16.0).abs() < 1e-6, "{me:?}");
        assert_eq!(s.units()[2].life, Life::Stunned { since: 5 });
        let seen = s.picture(1).unwrap().contacts.clone();
        assert!(seen.iter().any(|o| o.state == UnitState::Stunned));
        s.step(); // tick 65: finished
        assert_eq!(s.units()[2].life, Life::Disabled { since: 65 });
        assert_eq!(
            s.events()[1],
            LifeEvent {
                tick: 65,
                gate: 2,
                roster_index: 0,
                change: Change::Disabled { from_active: false },
                valid_hits: 1
            }
        );
        for _ in 66..120 {
            s.step();
        }
        let me = s.units()[0];
        assert!(me.pos.x > 170.0, "drove through the marker: {me:?}");
        let marker = s.units()[2];
        assert_eq!(marker.pos, Vec2::new(150.0, 95.0));
        let seen = s.picture(1).unwrap().contacts.clone();
        assert!(seen.iter().any(|o| o.state == UnitState::Disabled));
    }

    /// Ruleset §2: a protected unit "cannot be tagged". With ordinary
    /// protection a hit on tick 3 does nothing and records nothing.
    #[test]
    fn a_protected_unit_cannot_be_tagged_in_a_segment() {
        let mut rules = duel_rules();
        rules.params.protection_ticks = 60;
        let mut s = Segment::new_unvalidated(
            rules,
            duel(),
            vec![
                entry(1, 1, || Box::new(Still)),
                entry(2, 1, || Box::new(Still)),
            ],
            3,
        )
        .unwrap();
        s.script_hits([hit(3, 2, 0, 6)]);
        for _ in 0..5 {
            s.step();
        }
        let u = s.units()[1];
        assert!(u.protected);
        assert_eq!((u.life, u.ip), (Life::Active, 6));
        assert!(s.events().is_empty());
    }

    /// WI 5549: "a segment in which units are stunned, reboot and are
    /// disabled by scripted hits replays identically under every shuffle."
    /// Both teams lose units: stuns on the same tick on both sides, a grace
    /// hit, finishing hits, a reboot and a disable from active.
    #[test]
    fn the_life_cycle_replays_identically_under_every_shuffle() {
        let script = vec![
            hit(5, 1, 0, 6),
            hit(5, 2, 0, 6),
            hit(30, 1, 0, 2),
            hit(65, 2, 0, 1),
            hit(70, 2, 1, 6),
            hit(156, 1, 0, 3),
            hit(160, 2, 1, 2),
        ];
        let mut first = None;
        for order in [[1u32, 2], [2, 1]] {
            for key in [None, Some(7u64), Some(8)] {
                for reverse_script in [false, true] {
                    let entries = order
                        .iter()
                        .map(|&g| entry(g, 2, || Box::new(Forward(0.4))))
                        .collect();
                    let mut s = Segment::new_unvalidated(duel_rules(), duel(), entries, 9).unwrap();
                    let mut hits = script.clone();
                    if reverse_script {
                        hits.reverse();
                    }
                    s.script_hits(hits);
                    while !s.finished() {
                        if let Some(k) = key {
                            s.permute_units(k ^ u64::from(s.tick()));
                        }
                        s.step();
                    }
                    assert_eq!(s.tick(), 161, "the early end: 161 ticks played");
                    let got = (
                        s.units(),
                        s.events().to_vec(),
                        s.picture(1).cloned(),
                        s.picture(2).cloned(),
                        s.state_hash(),
                    );
                    match &first {
                        None => first = Some(got),
                        Some(f) => assert_eq!(&got, f, "{order:?} {key:?} {reverse_script}"),
                    }
                }
            }
        }
        let (units, events, ..) = first.unwrap();
        // Gate 2's last unit is disabled on 160: firing closes and, with
        // no lob in flight, the segment ends after that tick (S11).
        assert_eq!(events.last().map(|e| e.tick), Some(160));
        let changes: Vec<(u32, u32, Change)> =
            events.iter().map(|e| (e.tick, e.gate, e.change)).collect();
        assert_eq!(
            changes,
            vec![
                (5, 1, Change::Stunned),
                (5, 2, Change::Stunned),
                (65, 2, Change::Disabled { from_active: false }),
                (70, 2, Change::Stunned),
                (155, 1, Change::Rebooted),
                (156, 1, Change::Disabled { from_active: true }),
                (160, 2, Change::Disabled { from_active: false }),
            ]
        );
        assert!(units.iter().all(|u| u.energy.is_finite()));
    }

    // ------------------------------------- checkpoint 1 review (korg:5558)

    /// What an enemy controller saw of each contact on its own tick: the
    /// tick, the state and the raw bits of the velocity's components.
    type Sightings = Rc<RefCell<Vec<(u32, UnitState, u64, u64)>>>;

    /// Stands still and logs this tick's observations.
    struct Watcher(Sightings);
    impl Controller for Watcher {
        fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
            for o in view.picture.contacts.iter().filter(|o| o.tick == view.tick) {
                self.0.borrow_mut().push((
                    view.tick,
                    o.state,
                    o.velocity.x.to_bits(),
                    o.velocity.y.to_bits(),
                ));
            }
            MoveCommand {
                target_speed: 0.0,
                turn: 0.0,
            }
        }
    }
    struct Watchers(Sightings);
    impl TeamProgram for Watchers {
        fn name(&self) -> &str {
            "watchers"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(Watcher(self.0.clone()))
        }
    }

    /// Turns on the spot for its first `n` calls, then stands still.
    struct Spinner(u32);
    impl Controller for Spinner {
        fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
            let turn = if self.0 > 0 { 0.1 } else { 0.0 };
            self.0 = self.0.saturating_sub(1);
            MoveCommand {
                target_speed: 0.0,
                turn,
            }
        }
        fn replay_state(&self) -> Vec<u64> {
            vec![u64::from(self.0)]
        }
    }
    struct Spinners(u32);
    impl TeamProgram for Spinners {
        fn name(&self) -> &str {
            "spinners"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(Spinner(self.0))
        }
    }

    /// A1 (korg:5558, blocking): a stationary unit's velocity must not
    /// carry its heading in the signs of its zero components. Gate 2's
    /// Trooper turns on the spot to one of several headings, stands still,
    /// is stunned on tick 40 and finished on tick 110 (after its 60 grace
    /// ticks). Every observation an enemy controller receives, active and
    /// standing, just after the stun, deep in it and after the disable,
    /// carries positive zero in both components, whatever the heading.
    #[test]
    fn a_stationary_units_velocity_carries_no_heading() {
        let mut headings = Vec::new();
        for turns in [0u32, 8, 16, 24, 31, 45] {
            let seen = Sightings::default();
            // Gate 3 stays in contention out of sight, so play goes on
            // after gate 2's only unit is disabled (S12).
            let mut s = Segment::new_unvalidated(
                duel_rules(),
                duel_and_bystander(),
                vec![
                    entry_with(1, 1, Box::new(Watchers(seen.clone()))),
                    entry_with(2, 1, Box::new(Spinners(turns))),
                    entry(3, 1, || Box::new(Still)),
                ],
                3,
            )
            .unwrap();
            s.script_hits([hit(40, 2, 0, 6), hit(110, 2, 0, 1)]);
            for _ in 0..130 {
                s.step();
            }
            let target = s.units()[1];
            assert_eq!(target.life, Life::Disabled { since: 110 });
            headings.push(target.heading);
            let seen = seen.borrow();
            for want in [
                UnitState::Active { protected: false },
                UnitState::Stunned,
                UnitState::Disabled,
            ] {
                assert!(seen.iter().any(|o| o.1 == want), "{turns}: no {want:?}");
            }
            for &t in &[41, 42, 50, 111, 112] {
                assert!(seen.iter().any(|o| o.0 == t), "{turns}: nothing on {t}");
            }
            for &(t, state, x, y) in seen.iter() {
                assert_eq!((x, y), (0, 0), "turns {turns}, tick {t}, {state:?}");
            }
            let own = (target.velocity.x.to_bits(), target.velocity.y.to_bits());
            assert_eq!(own, (0, 0), "turns {turns}: summary");
        }
        headings.dedup();
        assert!(headings.len() >= 4, "{headings:?}");
    }

    /// Logs `(tick, own energy)` on each call and stands still.
    type Energies = Rc<RefCell<Vec<(u32, f64)>>>;
    struct EnergyLog(Energies);
    impl Controller for EnergyLog {
        fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
            self.0.borrow_mut().push((view.tick, view.me.energy));
            MoveCommand::default()
        }
    }
    struct EnergyLogs(Energies);
    impl TeamProgram for EnergyLogs {
        fn name(&self) -> &str {
            "energy"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(EnergyLog(self.0.clone()))
        }
    }

    /// A3 (korg:5558), quoting ruleset §4 [council]: "A stunned unit keeps
    /// recharging", and the reboot keeps stored energy. Astra's fixture: a
    /// depleted P1 unit (0.5 a tick, capacity 100; the reference
    /// Skirmisher, since the Trooper carries P2) holds 10 when it is
    /// stunned on S = 5; it reboots on S + 150 = 155. A reset to full, or
    /// a stun that stops the recharge, fails one of the exact values.
    #[test]
    fn a_stunned_unit_recharges_and_the_reboot_keeps_its_energy() {
        let log = Energies::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![
                entry(1, 1, || Box::new(Still)),
                TeamEntry {
                    entrant: 102,
                    gate: 2,
                    roster: Roster::from_groups(
                        "skirmisher",
                        vec![(1, crate::reference::skirmisher())],
                    ),
                    program: Box::new(EnergyLogs(log.clone())),
                },
            ],
            3,
        )
        .unwrap();
        s.script_hits([hit(5, 2, 0, 99)]);
        let energy = |s: &Segment| s.units()[1].energy;
        for _ in 0..5 {
            s.step();
        }
        let spec = &s.team(TeamId(2)).roster.units[0];
        assert_eq!((spec.energy_capacity, spec.recharge), (100.0, 0.5));
        // Tick 5's step 1 adds 0.5 to 9.5: the unit holds 10 when stunned.
        let i = s.units.iter().position(|u| u.team == TeamId(2)).unwrap();
        s.units[i].body.energy = 9.5;
        s.step();
        assert_eq!(s.units()[1].life, Life::Stunned { since: 5 });
        assert_eq!(energy(&s), 10.0, "immediately after the stun on S");
        s.step();
        assert_eq!(energy(&s), 10.5, "after step 1 on S+1");
        for _ in 7..155 {
            s.step();
        }
        assert_eq!(energy(&s), 84.5, "after step 1 on S+149");
        s.step();
        assert_eq!(s.units()[1].life, Life::Active);
        assert_eq!(energy(&s), 85.0, "after step 1 on S+150, the reboot");
        assert_eq!(log.borrow().last(), Some(&(155, 85.0)), "first call back");
    }

    /// A8 (korg:5558): the real salt derivation (ruleset v9 §6.1 [council],
    /// R8). Each observing team's salt is reproducible for the same seed
    /// and assignment, independent of entry order and of the field's array
    /// order, different for each observing team, and changed by a new
    /// competition seed or a new gate-to-entrant assignment. Over several
    /// seeds the same pair of hidden identities is ranked both ways, so the
    /// order follows the salt and not the identities.
    #[test]
    fn the_tie_break_salt_is_derived_per_segment_and_per_observer() {
        let salts = |seed: u64, reverse_entries: bool, reverse_arrays: bool, swap: bool| {
            let mut f = Field::crossroads();
            if reverse_arrays {
                f.gates.reverse();
                f.obstacles.reverse();
            }
            let mut entries: Vec<TeamEntry> = (1..=3u32)
                .map(|g| {
                    let mut e = entry(g, 1, || Box::new(Still));
                    if swap && g < 3 {
                        e.entrant = 100 + u64::from(3 - g);
                    }
                    e
                })
                .collect();
            if reverse_entries {
                entries.reverse();
            }
            let s = Segment::new_unvalidated(Rules::ref9(), f, entries, seed).unwrap();
            [1u32, 2, 3].map(|g| s.team(TeamId(g)).picture.salt())
        };
        let mut orders = std::collections::BTreeSet::new();
        for seed in 0..16u64 {
            let base = salts(seed, false, false, false);
            assert_eq!(base, salts(seed, false, false, false), "reproducible");
            assert_eq!(base, salts(seed, true, false, false), "entry order");
            assert_eq!(base, salts(seed, false, true, false), "array order");
            assert_eq!(base, salts(seed, true, true, false), "both orders");
            let distinct: std::collections::BTreeSet<u64> = base.into_iter().collect();
            assert_eq!(distinct.len(), 3, "one salt per observer: {base:?}");
            let swapped = salts(seed, false, false, true);
            for g in 0..3 {
                assert_ne!(base[g], salts(seed + 1000, false, false, false)[g]);
                assert_ne!(base[g], swapped[g], "assignment, gate {}", g + 1);
            }
            let s = Segment::new_unvalidated(
                Rules::ref9(),
                Field::crossroads(),
                (1..=3u32)
                    .map(|g| entry(g, 1, || Box::new(Still)))
                    .collect(),
                seed,
            )
            .unwrap();
            let p = &s.team(TeamId(1)).picture;
            let (a, b) = (unit_uid(TeamId(2), 0).0, unit_uid(TeamId(3), 0).0);
            orders.insert(p.tiebreak_rank(a) < p.tiebreak_rank(b));
        }
        assert_eq!(orders.len(), 2, "the order follows the derived salt");
    }

    /// A4 (korg:5558): several hits on one unit in one tick are resolved
    /// together, at segment level. Gate 2's Trooper (6 IP) takes 3, 3 and 1
    /// on tick 5 (one stun, three valid hits), two grace hits on tick 30
    /// (nothing), and 1, 2 and 1 on tick 65, the first tick after grace
    /// (one disable, all three valid). Gate 1's Trooper is stunned on tick
    /// 5, reboots on 155 with 3 IP and no reboot left, and takes 2 and 1 on
    /// that tick: the reboot is logged before the disable. Same result with
    /// the script reversed and the engine's units permuted every tick.
    #[test]
    fn simultaneous_hits_on_one_unit_resolve_together_in_a_segment() {
        let script = vec![
            hit(5, 2, 0, 3),
            hit(5, 2, 0, 3),
            hit(5, 2, 0, 1),
            hit(5, 1, 0, 6),
            hit(30, 2, 0, 6),
            hit(30, 2, 0, 1),
            hit(65, 2, 0, 1),
            hit(65, 2, 0, 2),
            hit(65, 2, 0, 1),
            hit(155, 1, 0, 2),
            hit(155, 1, 0, 1),
        ];
        let want = vec![
            (5, 1, Change::Stunned, 1),
            (5, 2, Change::Stunned, 3),
            (65, 2, Change::Disabled { from_active: false }, 3),
            (155, 1, Change::Rebooted, 0),
            (155, 1, Change::Disabled { from_active: true }, 2),
        ];
        let mut first = None;
        for reverse in [false, true] {
            for key in [None, Some(3u64), Some(11)] {
                let mut s = Segment::new_unvalidated(
                    duel_rules(),
                    duel(),
                    vec![
                        entry(1, 2, || Box::new(Still)),
                        entry(2, 2, || Box::new(Still)),
                    ],
                    5,
                )
                .unwrap();
                let mut hits = script.clone();
                if reverse {
                    hits.reverse();
                }
                s.script_hits(hits);
                while s.tick() < 170 {
                    if let Some(k) = key {
                        s.permute_units(k ^ u64::from(s.tick()));
                    }
                    s.step();
                }
                let got: Vec<(u32, u32, Change, u32)> = s
                    .events()
                    .iter()
                    .map(|e| (e.tick, e.gate, e.change, e.valid_hits))
                    .collect();
                assert_eq!(got, want, "reverse {reverse}, key {key:?}");
                let hash = s.state_hash();
                match first {
                    None => first = Some(hash),
                    Some(f) => assert_eq!(hash, f, "reverse {reverse}, key {key:?}"),
                }
            }
        }
    }

    /// The hash sees the life state: two segments identical but for one
    /// scripted hit that changes nothing visible to movement differ.
    #[test]
    fn the_life_state_is_in_the_state_hash() {
        let run = |power: u32| {
            let mut s = Segment::new_unvalidated(
                duel_rules(),
                duel(),
                vec![
                    entry(1, 1, || Box::new(Still)),
                    entry(2, 1, || Box::new(Still)),
                ],
                3,
            )
            .unwrap();
            s.script_hits([hit(2, 2, 0, power)]);
            for _ in 0..4 {
                s.step();
            }
            s.state_hash()
        };
        assert_ne!(run(1), run(2), "IP");
        // Scripted hits still to come are state too.
        let pending = |tick: u32| {
            let mut s = Segment::new_unvalidated(
                duel_rules(),
                duel(),
                vec![
                    entry(1, 1, || Box::new(Still)),
                    entry(2, 1, || Box::new(Still)),
                ],
                3,
            )
            .unwrap();
            s.script_hits([hit(tick, 2, 0, 1)]);
            s.state_hash()
        };
        assert_ne!(pending(10), pending(11));
    }
}
