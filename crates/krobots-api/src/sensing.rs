//! The team picture and the records in it (ruleset v8 §6, v10 §6.1, §9.3):
//! what a team may know of the field and of other teams, with team-local
//! labels and identities only.
//!
//! The simulator keeps the picture up to date; a coach or controller reads
//! it. Nothing here names an engine identity, a gate number or a seed.

use crate::catalogue::SizeClass;
use crate::geom::{Circle, Rect, Vec2};

/// A team as one observing team labels it. `TeamLabel(0)` is always the
/// observer's own team; other teams are numbered from 1 in the order the
/// observer first saw them (N5). Labels disclose no gate, gate-array
/// position or assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TeamLabel(pub u8);

/// A unit's state as an observer sees it (ruleset §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitState {
    /// Active; `protected` while under deployment protection.
    Active {
        /// Under deployment protection.
        protected: bool,
    },
    /// Stunned.
    Stunned,
    /// Disabled for the rest of the segment.
    Disabled,
}

impl UnitState {
    /// Whether a unit in this state senses: active and unprotected only.
    pub fn senses(self) -> bool {
        matches!(self, UnitState::Active { protected: false })
    }

    /// Whether its footprint blocks vision: active unprotected, or stunned.
    pub fn blocks_vision(self) -> bool {
        matches!(
            self,
            UnitState::Active { protected: false } | UnitState::Stunned
        )
    }
}

/// A point-sampled circular arc: its two ends and its midpoint. A single
/// point of tangency has all three equal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcPiece {
    /// One end.
    pub from: Vec2,
    /// The arc's midpoint.
    pub mid: Vec2,
    /// The other end.
    pub to: Vec2,
}

/// The revealed geometry of one block: the obstacle clipped to its grid
/// square.
#[derive(Clone, Debug, PartialEq)]
pub enum BlockShape {
    /// A polygon obstacle clipped to its square: the clipped vertices.
    Polygon(Vec<Vec2>),
    /// A circular obstacle clipped to its square: its arcs inside the
    /// square, and the straight chords along the square's edges.
    Round {
        /// Arcs of the obstacle's real boundary.
        arcs: Vec<ArcPiece>,
        /// Chords where the grid cuts the obstacle.
        chords: Vec<(Vec2, Vec2)>,
    },
}

/// A discovery-grid square, `(column, row)`.
pub type Cell = (i32, i32);

/// A contact identity local to the observing team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContactId(pub u32);

/// An obstacle identity local to the discovering team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObstacleId(pub u32);

/// The last observation of an enemy unit (ruleset §6.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observation {
    /// Team-local contact identity.
    pub contact: ContactId,
    /// Centre.
    pub pos: Vec2,
    /// Velocity.
    pub velocity: Vec2,
    /// Chassis size.
    pub size: SizeClass,
    /// The unit's team, as the observer labels it.
    pub team: TeamLabel,
    /// State, including the protected flag.
    pub state: UnitState,
    /// Tick observed.
    pub tick: u32,
}

/// A discovered enemy gate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnownGate {
    /// Its rectangle.
    pub area: Rect,
    /// Its owning team, as the observer labels it.
    pub team: TeamLabel,
    /// Tick discovered.
    pub tick: u32,
}

/// An observed launch pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnownPad {
    /// Centre and radius.
    pub disc: Circle,
    /// Last tick it was seen closed.
    pub seen_closed: u32,
    /// The tick it was first seen open, if it has been.
    pub seen_open: Option<u32>,
}

/// A discovered obstacle: its team-local identity and the blocks found so
/// far, in cell order.
#[derive(Clone, Debug, PartialEq)]
pub struct KnownObstacle {
    /// Team-local identity.
    pub id: ObstacleId,
    /// Discovered blocks.
    pub blocks: Vec<(Cell, BlockShape)>,
}

/// A firing reveal (ruleset v10 §5.3 [council]): "A firing reveal contains
/// exactly the firing tick and the firing unit's centre at launch. It
/// contains no team, unit or contact identity, weapon or emitter
/// identification, heading, aim point, impact position, result, receiver
/// identity or receiver count." It is delivered on the tick after `tick`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiringReveal {
    /// The firing tick.
    pub tick: u32,
    /// The firing unit's centre at launch.
    pub pos: Vec2,
}

/// A hit report (ruleset v10 §5.3 [council]): "The report contains exactly
/// that unit's friendly roster position, the impact tick, the shot's launch
/// tick and the firing unit's centre at launch. It contains no firing-team
/// or firing-unit identity, weapon or emitter identification, power, IP
/// removed, impact position, scoring information or other result." It is
/// delivered on the tick after `impact_tick`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitReport {
    /// The roster position of the friendly unit that was hit.
    pub roster_index: usize,
    /// The tick the shot landed.
    pub impact_tick: u32,
    /// The tick the shot was launched (the same as the impact tick for a
    /// beam).
    pub launch_tick: u32,
    /// The firing unit's centre at launch.
    pub launch_pos: Vec2,
}

/// A cell of the arena broadcast grid (ref-9 §2 [council]): four equal
/// columns and four equal rows, numbered from zero rightward and downward.
/// Ordered row-major: row first, then column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BroadcastCell {
    /// Row, 0 to 3, increasing downward.
    pub row: u8,
    /// Column, 0 to 3, increasing rightward.
    pub column: u8,
}

impl BroadcastCell {
    /// The cell a centre occupies on a `width` × `height` field (ref-9 §2
    /// [council]): "`column = min(3, floor(4x/W))`, `row = min(3,
    /// floor(4y/H))`. An internal grid line belongs to the cell on its
    /// right or below it. The outer right and bottom edges belong to the
    /// last column and row. Use the centre alone, without footprint,
    /// rounding or geometric tolerance."
    pub fn of(pos: Vec2, width: f64, height: f64) -> Self {
        let index = |v: f64, extent: f64| -> u8 {
            let i = (4.0 * v / extent).floor();
            if i >= 3.0 {
                3
            } else if i <= 0.0 {
                0
            } else {
                i as u8
            }
        };
        Self {
            row: index(pos.y, height),
            column: index(pos.x, width),
        }
    }

    /// The cell's bounds on a `width` × `height` field (ref-10 §2 T11
    /// [council]): "For cell `(row, column)` the field bounds are `column ×
    /// W/4` to `(column + 1) × W/4` in x and `row × H/4` to `(row + 1) ×
    /// H/4` in y."
    ///
    /// Membership is [`BroadcastCell::of`], not [`Rect::contains`]: the
    /// rectangle includes all four edges, so an internal grid line lies in
    /// two adjacent rectangles but belongs to only one cell, the one to its
    /// right or below it.
    pub fn bounds(self, width: f64, height: f64) -> Rect {
        let (c, r) = (f64::from(self.column), f64::from(self.row));
        Rect {
            min: Vec2::new(c * width / 4.0, r * height / 4.0),
            max: Vec2::new((c + 1.0) * width / 4.0, (r + 1.0) * height / 4.0),
        }
    }

    /// The midpoint of the cell's bounds (ref-10 §2 T11 [council]: "Its
    /// centre is the midpoint of those bounds").
    pub fn centre(self, width: f64, height: f64) -> Vec2 {
        let b = self.bounds(width, height);
        Vec2::new((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0)
    }
}

/// One arena broadcast as one team receives it (ruleset v10 §9.3
/// [council]): "A broadcast contains only its tick, the receiving team's
/// local labels for the teams represented, and their occupied cells."
/// Entries are in increasing local-label order, cells in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub struct Broadcast {
    /// The tick it was made and delivered on.
    pub tick: u32,
    /// Each team with an active or stunned unit (ruleset v10 §9.3 [Ken]):
    /// its label and the distinct cells holding the centres of its active
    /// and stunned units, with nothing to say which.
    pub teams: Vec<(TeamLabel, Vec<BroadcastCell>)>,
}

/// What a controller may see of its team's picture (ruleset §6): plain
/// observation records and nothing that could reveal an engine identity.
///
/// Besides ordinary knowledge it holds the team's combat observation
/// histories (ruleset v10 §6.1 [council]): "separate histories of firing
/// reveals and hit reports (§5.3). Events from tick `t` become available
/// together in step 2 of tick `t + 1`, before any coach or controller
/// runs, and remain in the picture for the rest of the segment." Each
/// history is in its canonical order and keeps identical records as
/// separate entries; nothing links a reveal, a report and a contact.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// Enemy contacts' last observations, by contact identity. Stale
    /// contacts stay, with the tick they were last seen.
    pub contacts: Vec<Observation>,
    /// Discovered obstacles by team-local identity.
    pub obstacles: Vec<KnownObstacle>,
    /// Discovered enemy gates, by team label.
    pub gates: Vec<KnownGate>,
    /// Observed launch pads, by position.
    pub pads: Vec<KnownPad>,
    /// Enemy teams the team has labelled so far. Its own team is label 0.
    pub teams_seen: usize,
    /// Every firing reveal delivered so far, in canonical order.
    pub reveals: Vec<FiringReveal>,
    /// Every hit report delivered so far, in canonical order.
    pub hit_reports: Vec<HitReport>,
    /// Every arena broadcast so far, oldest first (ruleset v10 §9.3).
    pub broadcasts: Vec<Broadcast>,
}
