//! The team program and controller contracts, and everything they are
//! given and give back (ruleset v11 §6.2, §8, §10.3; ref-10 §6).
//!
//! A [`TeamProgram`] is a team's code. At the start of a segment the
//! simulator asks it for its [`Coach`], if it has one, handing it a
//! [`CoachSetup`]; and for one [`Controller`] per unit as the unit deploys,
//! handing it a [`UnitSetup`]. On tick 0 and every coach period after, the
//! coach receives a [`CoachView`] and fills one order slot per roster
//! position. Each tick an active unit's controller receives a [`View`],
//! with its standing order, and returns a [`MoveCommand`] and its
//! [`FireRequest`]s. Coach and controllers also borrow their own private
//! random stream ([`Draws`]) for each call. Nothing else passes between a
//! team and the simulator (ruleset v11 §7, T8 [council]: "There is no
//! additional unit-to-unit, unit-to-coach or coach-to-unit message
//! channel").

use crate::catalogue::Catalogue;
use crate::config::{MatchParams, MovementParams};
use crate::geom::{Rect, Vec2};
use crate::movement::MoveCommand;
use crate::orders::Order;
use crate::random::Draws;
use crate::sensing::{ContactId, Picture};
use crate::unit::UnitSpec;

/// A unit controller (ref-7 §6). Each tick it gives one movement command
/// and, if it has emitters, its firing requests. It sees only its
/// [`View`] and draws only from its own stream.
pub trait Controller {
    /// This tick's command. `draws` is the controller's private random
    /// stream, borrowed for this call.
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand;

    /// This tick's firing requests, in the order they are to be taken
    /// (ref-8 §4.9). Called right after [`Controller::command`], on the same
    /// tick, the same view and the same stream: together the two calls are
    /// the unit's one command (ruleset v11 §10.3, T12). Aims are absolute
    /// and taken from the unit's position after movement. The default
    /// fires nothing.
    fn fire(&mut self, view: &View, draws: &mut dyn Draws) -> Vec<FireRequest> {
        let _ = (view, draws);
        Vec::new()
    }

    /// The controller's private state, as words, for replay comparison
    /// (N8): the state hash covers it, so two runs that agree on the hash
    /// agree on what every controller will do next.
    ///
    /// The contract (ruleset v11 §10.3, T12 [council]): "Each coach and
    /// controller declares all persistent private state capable of
    /// affecting a future output. Its replay-state operation is
    /// deterministic and side-effect-free. An empty declaration is valid
    /// only when there is no such state." State kept from random draws is
    /// included.
    fn replay_state(&self) -> Vec<u64> {
        Vec::new()
    }
}

/// A team's coach (ruleset v11 §8; ref-10 §6). It runs on tick 0 and every
/// coach period after, before the controllers, on the same observations,
/// whatever its units are doing (T1 [council]). "Its only output affecting
/// play is the set of orders specified in the reference configuration. It
/// cannot command movement or firing directly" (T2 [agreed]).
pub trait Coach {
    /// One coach call. `slots` has one entry per roster position, in
    /// deployment order, each `None` when the call begins. Leave a slot
    /// `None` to keep that unit's standing order; set it to a complete
    /// replacement to change it. Replacements are checked one by one: a
    /// malformed one is refused and the old order stands (ref-10 §6 T7).
    /// The coach is not told which were refused; the next call's
    /// [`CoachView::orders`] shows the standing orders that resulted.
    /// `draws` is the coach's private random stream, borrowed for this call.
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws);

    /// The coach's private state, as words, for replay comparison, under
    /// the same contract as [`Controller::replay_state`].
    fn replay_state(&self) -> Vec<u64> {
        Vec::new()
    }
}

/// A team's code: it makes one controller per unit as the unit deploys.
///
/// Construction is deterministic from what [`UnitSetup`] holds (ref-10 §6
/// T3 as amended at sprint 006 checkpoint 1, H8 [council]): "the fixed
/// team program, its parameters, the team's permitted roster and
/// deployment information, the starting field information specified in
/// ruleset §2 and the public mechanics specified in ruleset §6.2.
/// Construction supplies no dynamic observation, private random draw or
/// additional communication channel." A program holds no mutable state that affects
/// later construction or play (ruleset v11 §10.3 T12 [council]).
///
/// **Every method is a program operation** (ruleset v11 §8, T15
/// [council], sprint 006 checkpoint 2, J1): identification, construction,
/// each call and each replay declaration. A panic in any of them fails the
/// run. The engine identifies a program once, when the segment is set up,
/// and collects replay declarations straight after construction and after
/// each call; results, the state hash and the viewer read what it
/// collected and never call team code.
///
/// **The version contract** (ruleset v11 §10.3, T16 [council], sprint 006
/// checkpoint 2, J8): "A single team-program version may identify the
/// coach and all team-written controllers if it uniquely identifies their
/// implementations. Record separately every fixed entry parameter not
/// uniquely determined by that version and the recorded roster and match
/// configuration." So a version names the whole team implementation, its
/// coach and every controller: change any of them and the version
/// changes. A parameter the version does not determine (the reference
/// teams' `hold_fire` switch is one, recorded by the runner) must be
/// recorded beside it; when independently configurable programs arrive,
/// the entry will declare its parameters.
pub trait TeamProgram {
    /// The program's name, recorded with every result. Called once, when
    /// the segment is set up.
    fn name(&self) -> &str;
    /// Its version, recorded with every result (ruleset §10.3): it
    /// identifies the coach and every controller together (see above).
    /// Called once, when the segment is set up.
    fn version(&self) -> &str;
    /// The controller for one roster unit, called once, when it deploys.
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller>;
    /// The team's coach, called once at the start of each segment, before
    /// tick 0's coach call. The default is no coach: "A team supplying
    /// none makes no order changes" (ref-10 §6 T3 [council]), so its units
    /// keep their default orders.
    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        let _ = setup;
        None
    }
}

/// What a team program is given to build its coach: the same permitted
/// static information as [`UnitSetup`], without a unit.
#[derive(Clone, Copy, Debug)]
pub struct CoachSetup<'a> {
    /// The team's whole roster, in deployment order.
    pub roster: &'a [RosterEntry],
    /// The field as the team knows it before sensing.
    pub arena: &'a Arena,
    /// The public mechanics in force.
    pub mechanics: &'a Mechanics,
}

/// What a team program is given to build one unit's controller: the unit's
/// roster place and design, and the same permitted static information every
/// call of the team's programs receives (ruleset v11 §6.2, T2 and T10
/// [agreed]: "These restrictions apply to coaches and to program
/// construction as well as to controllers").
#[derive(Clone, Copy, Debug)]
pub struct UnitSetup<'a> {
    /// The unit's zero-based place in the team's deployment roster.
    pub roster_index: usize,
    /// Its built design (the same as `roster[roster_index].spec`).
    pub spec: &'a UnitSpec,
    /// The team's whole roster, in deployment order.
    pub roster: &'a [RosterEntry],
    /// The field as the team knows it before sensing.
    pub arena: &'a Arena,
    /// The public mechanics in force.
    pub mechanics: &'a Mechanics,
}

/// One unit of the team's own roster as every program of the team knows it
/// (ruleset v11 §6.2, T2 [agreed]): "the team's complete roster in
/// deployment order, each roster unit's built design, pad and scheduled
/// deployment tick". Fixed for the segment.
#[derive(Clone, Debug, PartialEq)]
pub struct RosterEntry {
    /// Its zero-based place in the deployment roster.
    pub roster_index: usize,
    /// Its built design.
    pub spec: UnitSpec,
    /// Its launch pad's centre.
    pub pad: Vec2,
    /// The tick it deploys on.
    pub deploys_on: u32,
}

/// The public rules and numerical mechanics in force, at their effective
/// values (ruleset v11 §6.2, T10 [agreed]): "A team may know the public
/// rules and numerical mechanics in force, including the component
/// catalogue, movement and weapon parameters, deployment and coach periods,
/// broadcast schedule and grid, and configured segment tick limit. A
/// configured override of a public parameter is supplied at its effective
/// value. These inputs are identical for all teams in the segment."
///
/// The configured tick limit is `params.segment_ticks`; the broadcast
/// schedule is [`MatchParams::broadcasts_on`] and the grid is
/// [`crate::sensing::BroadcastCell`].
#[derive(Clone, Debug, PartialEq)]
pub struct Mechanics {
    /// The component catalogue, the spec scout and the Trooper.
    pub catalogue: Catalogue,
    /// Match parameters, overrides applied.
    pub params: MatchParams,
    /// The movement model's constants.
    pub movement: MovementParams,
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
    /// Current integrity points (a unit knows its own status, ruleset
    /// §3.3).
    pub ip: u32,
    /// Its launch pad's centre.
    pub pad: Vec2,
}

/// A friendly unit's last report (ruleset v9 §6.2 [agreed]): "An active
/// unit, including a protected one, reports its position, heading,
/// velocity, current IP, energy and protection flag at the observation
/// step. A stunned unit reports only its condition and scheduled return. A
/// disabled unit reports its final change of state." And (v9 [council],
/// korg:5560 Q3): "An active unit, including a protected one, also reports
/// the ready tick of each of its emitters, in emitter order."
#[derive(Clone, Debug, PartialEq)]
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
        /// Current integrity points.
        ip: u32,
        /// Energy in store.
        energy: f64,
        /// Under deployment protection.
        protected: bool,
        /// Each emitter's ready tick, in emitter order (ref-8 §4.9
        /// [council]: "The emitter is ready whenever the current tick is
        /// at least its ready tick").
        ready: Vec<u32>,
    },
    /// Stunned: its condition and its scheduled return, nothing else.
    Stunned {
        /// The tick it reboots on.
        returns_on: u32,
    },
    /// Disabled: its final change of state.
    Disabled {
        /// The tick it was disabled on.
        since: u32,
    },
}

/// One entry of a team's own roster, with its last report.
#[derive(Clone, Debug, PartialEq)]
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

/// Everything a coach may see on one of its calls (ruleset v11 §6.2, T2
/// [agreed] as amended by the refusal notice): the shared team inputs and
/// "the standing order for every roster unit, as it stood before this
/// coach call". It holds no unit of its own, no unit's private firing
/// results and no refusal notice.
#[derive(Clone, Copy, Debug)]
pub struct CoachView<'a> {
    /// The tick.
    pub tick: u32,
    /// The team's roster with each unit's last report, in roster order.
    pub team: &'a [FriendlyReport],
    /// The team picture, this tick's observations included.
    pub picture: &'a Picture,
    /// The field as the team knows it before sensing.
    pub arena: &'a Arena,
    /// The team's whole roster, in deployment order.
    pub roster: &'a [RosterEntry],
    /// The public mechanics in force.
    pub mechanics: &'a Mechanics,
    /// Every roster unit's standing order before this call, by roster
    /// position, waiting, stunned and disabled units included.
    pub orders: &'a [Order],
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
    /// The team's whole roster, in deployment order: each unit's design,
    /// pad and deployment tick (ruleset v11 §6.2, T2 [agreed]).
    pub roster: &'a [RosterEntry],
    /// The public mechanics in force (ruleset v11 §6.2, T10 [agreed]).
    pub mechanics: &'a Mechanics,
    /// The result of each firing request this controller issued on its
    /// previous call, in request order; empty if it issued none. Supplied
    /// once (ruleset §6.2 v9 [council]: "Results become available at the
    /// next observation step and are supplied once, on the controller's
    /// next call. A stun does not discard pending results.").
    pub results: &'a [FireResult],
    /// Its own unit's standing order (ref-10 §6 T6 [council]: "A
    /// controller receives its standing order on every call"), after this
    /// tick's coach call if there was one.
    pub order: &'a Order,
    /// A pending order-refusal notice: the tick on which the coach's
    /// replacement for this unit was refused, and nothing else (ruleset
    /// v11 §6.2 [agreed]: "It supplies neither the refused order nor the
    /// reason for refusal"). Supplied once, to this call's `command` and
    /// `fire` alike; kept for a waiting or stunned unit until it next runs.
    pub refused: Option<u32>,
}

/// What a firing request aims at (ref-8 §4.9 [council]): "A beam request
/// supplies an absolute field heading using §1. A lob request supplies an
/// absolute field point."
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// A beam's absolute field heading, radians (ref-8 §1).
    Heading(f64),
    /// A lob's absolute field point.
    Point(Vec2),
}

/// One firing request: an emitter, numbered from zero in the unit's
/// declared component order counting emitters only, and its aim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireRequest {
    /// The emitter's number.
    pub emitter: usize,
    /// Its aim.
    pub aim: Aim,
    /// An optional targeting annotation for a lob: the enemy contact it is
    /// meant for (ref-10 §9.6, T20 [council]). Recorded for instrumentation
    /// only: it "has no effect on request validation, firing results,
    /// random draws, impact, scoring, observations or coach orders". Use
    /// `None` for a beam or to leave it out.
    pub target: Option<ContactId>,
}

impl FireRequest {
    /// A beam request on an absolute heading.
    pub fn beam(emitter: usize, heading: f64) -> Self {
        Self {
            emitter,
            aim: Aim::Heading(heading),
            target: None,
        }
    }

    /// A lob request at an absolute field point, without an annotation.
    pub fn lob(emitter: usize, point: Vec2) -> Self {
        Self {
            emitter,
            aim: Aim::Point(point),
            target: None,
        }
    }
}

/// Why a firing request was refused (ref-9 §4.9 [council]). Where several
/// reasons apply, the first in this order: "nonexistent emitter, duplicate
/// request, wrong aim kind, non-finite aim, firing closed, protected unit,
/// emitter not ready, lob aim outside the field, lob aim outside the emitter's
/// permitted distance, insufficient energy. The first four reasons each
/// record one controller fault."
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Refusal {
    /// No emitter has that number. A fault.
    NoSuchEmitter,
    /// A second request for the same emitter this tick. A fault.
    Duplicate,
    /// A heading for a lob or a point for a beam. A fault.
    WrongAimKind,
    /// A heading or point that is not finite. A fault.
    NonFiniteAim,
    /// Firing has closed (ruleset v10 §9.6; ref-9 §4.9 [council]): "every
    /// otherwise well-formed firing request is refused with
    /// `FiringClosed`, before the protection, readiness, aim-legality and
    /// energy checks." Not a fault.
    FiringClosed,
    /// The unit is under deployment protection.
    Protected,
    /// The emitter's ready tick is later than this tick.
    NotReady,
    /// A lob aim point outside the field.
    AimOffField,
    /// A lob aim point nearer than the minimum range or beyond the maximum.
    AimOutOfRange,
    /// The energy left cannot pay for the shot.
    NoEnergy,
}

impl Refusal {
    /// Whether this refusal records a controller fault.
    pub fn is_fault(self) -> bool {
        matches!(
            self,
            Refusal::NoSuchEmitter
                | Refusal::Duplicate
                | Refusal::WrongAimKind
                | Refusal::NonFiniteAim
        )
    }
}

/// The result of one firing request, private to the controller that issued
/// it (ruleset §6.2 v9 [council]). It "describes acceptance for launch
/// only" (ref-8 §4.9): it reveals no contact, obstruction, impact, hit,
/// miss, foul, accuracy draw or effect on any unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FireResult {
    /// Accepted: energy spent, cooldown started, the shot launched.
    Fired,
    /// Refused, and why.
    Refused(Refusal),
}
