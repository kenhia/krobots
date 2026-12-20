//! The team program and controller contracts, and everything they are
//! given and give back (ruleset v11 §6.2, §8, §10.3; ref-10 §6).
//!
//! A [`TeamProgram`] is a team's code. The simulator asks it for one
//! [`Controller`] per unit as the unit deploys, handing it a [`UnitSetup`].
//! Each tick an active unit's controller receives a [`View`] and returns a
//! [`MoveCommand`] and its [`FireRequest`]s. Nothing else passes between a
//! team and the simulator.

use crate::catalogue::Catalogue;
use crate::config::{MatchParams, MovementParams};
use crate::geom::{Rect, Vec2};
use crate::movement::MoveCommand;
use crate::sensing::Picture;
use crate::unit::UnitSpec;

/// A unit controller (ref-7 §6). Each tick it gives one movement command
/// and, if it has emitters, its firing requests. It sees only its
/// [`View`].
pub trait Controller {
    /// This tick's command.
    fn command(&mut self, view: &View) -> MoveCommand;

    /// This tick's firing requests, in the order they are to be taken
    /// (ref-8 §4.9). Called right after [`Controller::command`], on the same
    /// tick and the same view: together the two calls are the unit's one
    /// command. Aims are absolute and taken from the unit's position after
    /// movement. The default fires nothing.
    fn fire(&mut self, view: &View) -> Vec<FireRequest> {
        let _ = view;
        Vec::new()
    }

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
///
/// Construction is deterministic from what [`UnitSetup`] holds (ref-10 §6
/// T3 as amended at sprint 006 checkpoint 1, H8 [council]): "the fixed
/// team program, its parameters, the team's permitted roster and
/// deployment information, the starting field information specified in
/// ruleset §2 and the public mechanics specified in ruleset §6.2.
/// Construction supplies no dynamic observation, private random draw or
/// additional communication channel." A program holds no mutable state that affects
/// later construction or play (ruleset v11 §10.3 T12 [council]).
pub trait TeamProgram {
    /// The program's name, recorded with every result.
    fn name(&self) -> &str;
    /// Its version, recorded with every result (ruleset §10.3).
    fn version(&self) -> &str;
    /// The controller for one roster unit, called once, when it deploys.
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller>;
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
