//! Coach orders (ref-10 §6, T4 to T7).
//!
//! A coach call fills one slot per roster position: `None` leaves that
//! unit's standing order as it is, `Some(order)` supplies one complete
//! replacement (T4 [agreed]: "Each slot either leaves the standing order
//! unchanged or supplies one complete replacement. [...] There is no
//! separate group or broadcast order."). The simulator checks each
//! replacement's structure and either makes it the standing order or
//! refuses it, keeping the old one (T7); either way the next coach call
//! sees the standing orders that resulted. A controller receives its own
//! unit's standing order on every call, and a pending refusal notice once.

use crate::geom::Vec2;
use crate::sensing::ContactId;

/// The highest mode number (ref-10 §6: "A mode is a number from 0 to 15").
pub const MAX_MODE: u8 = 15;

/// The named modes (ref-10 §6). Modes 5 to 15 have team-defined meanings.
/// "Named modes describe the coach's declared intent. Team-written
/// controllers determine how to carry it out; the simulator enforces the
/// structure of an order, not whether a unit obeyed its meaning."
pub mod mode {
    /// Reach and remain near the waypoint. Engage suitable enemies from
    /// there. The default.
    pub const HOLD: u8 = 0;
    /// Travel toward the waypoint, gathering observations and avoiding
    /// engagements.
    pub const SCOUT: u8 = 1;
    /// Engage the designated enemy or position. Without a target, advance
    /// toward the waypoint and seek engagements.
    pub const ATTACK: u8 = 2;
    /// Accompany and protect the designated friendly unit. Without a valid
    /// friendly target, hold at the waypoint.
    pub const ESCORT: u8 = 3;
    /// Prioritize reaching the waypoint and disengaging. Fire when doing
    /// so does not compromise withdrawal.
    pub const RETREAT: u8 = 4;
}

/// An order. Which kind a unit takes depends on the unit: a custom unit or
/// Trooper takes a [`UnitOrder`], an XS spec scout a [`ScoutOrder`]. The
/// wrong kind is refused (T7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// For a custom unit or a Trooper.
    Unit(UnitOrder),
    /// For an XS spec scout.
    Scout(ScoutOrder),
}

/// An order for a custom unit or a Trooper (ref-10 §6 T5 [agreed]):
/// "exactly one mode numbered 0 through 15, one absolute field waypoint,
/// one optional target, and four unsigned 32-bit data words."
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitOrder {
    /// 0 to [`MAX_MODE`]; see [`mode`].
    pub mode: u8,
    /// An absolute field point, finite and within the closed field
    /// boundary.
    pub waypoint: Vec2,
    /// The optional target. `None` is distinct from every target value.
    pub target: Option<Target>,
    /// Order data: "A team's coach and controllers agree on their
    /// interpretation." Every bit pattern is accepted. Unused words are
    /// zero.
    pub data: [u32; 4],
}

impl UnitOrder {
    /// A plain order: a mode and a waypoint, no target, zero data.
    pub fn new(mode: u8, waypoint: Vec2) -> Self {
        Self {
            mode,
            waypoint,
            target: None,
            data: [0; 4],
        }
    }
}

/// An order's optional target (ref-10 §6 T5 [agreed]): "exactly one of a
/// team-local enemy contact identity, a friendly roster position or an
/// absolute field point."
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// An enemy contact in the team's picture when the order is issued. A
    /// stale contact is still a valid reference; the simulator never
    /// resolves it to where the unit is now.
    Enemy(ContactId),
    /// A friendly unit, by its zero-based roster position.
    Friend(usize),
    /// An absolute field point, finite and within the closed boundary.
    Point(Vec2),
}

/// An XS spec scout's order (ref-11 §6 [agreed], Ken 2026-12-20): "An XS
/// spec scout order is exactly `GoTo { point, keep_away }` or `Recall`. The
/// point follows the ordinary scout destination rules above. `keep_away` is
/// a required Boolean and accepts either value. `Recall` has no fields.
/// Neither order carries a mode, optional target or team-defined order
/// data."
///
/// What the scout does with them is the fixed controller's specification,
/// `scout-2` (published beside the `krobots-scout` source).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScoutOrder {
    /// Travel to `point` and stay there (ref-12 §8.1), applying keep-away
    /// from recently observed active enemies other than XS contacts (enemy
    /// scouts) when `keep_away` is true.
    GoTo {
        /// An absolute field point, finite and within the closed field
        /// boundary.
        point: Vec2,
        /// Whether the scout keeps 160 m from recently observed active
        /// enemies of size S, M or L (ref-12 §8.1 [Ken]: "Active XS
        /// contacts do not cause avoidance"). The default order has it on.
        keep_away: bool,
    },
    /// Return to the centre of its own gate area and stay there, with
    /// keep-away disabled.
    Recall,
}

impl ScoutOrder {
    /// `GoTo { point, keep_away: true }`: the default order's setting.
    pub fn go_to(point: Vec2) -> Self {
        ScoutOrder::GoTo {
            point,
            keep_away: true,
        }
    }
}
