//! Sensing, obstacle discovery by block, gate discovery, launch-pad
//! observations and the team picture (ref-6 §2.1, §4.4; ruleset v7 §6, §7).
//!
//! **Sensors.** Each sensor is tested alone: a point is sensed by a sensor
//! when it is within the sensor's range, inside its arc and in clear line
//! of sight from the sensing unit's centre (ref-6 §4.4). A long sensor
//! never lends its range to a short sensor's arc.
//!
//! **Line of sight.** A sight line is blocked by a static obstacle, a closed
//! launch pad, or the footprint of an active unprotected or stunned unit
//! (ruleset §4 "Blocking"; protected units block movement only), other than
//! the observer and, when observing a unit, the observed one. "Cross" is
//! read as passing through the occluder's interior: a sight line that only
//! touches an occluder's boundary is not blocked (see [`SIGHT_EPSILON`]).
//!
//! **Discovery.** Static obstacles are cut into blocks by the 40 m grid
//! anchored at the origin. A block is discovered when some point of the
//! obstacle's real exterior boundary lying in that block's square is
//! sensed. Grid edges are not boundary. Visibility along a boundary piece
//! can only change where the piece meets the range circle, an arc edge, a
//! sight line through an occluder's vertex or tangent, or an occluder's
//! boundary, so testing those parameters and the midpoints between them
//! decides the piece exactly, with no sampling. Gates and closed pads use
//! the same machinery on their boundaries: the visible region is
//! star-shaped about the observer, so if any point of a region is sensed,
//! so is a point of its boundary.
//!
//! **Team picture.** Everything a team's sensing units sense goes into one
//! picture the same tick (ruleset §7). Contacts, obstacles and pads carry
//! team-local identities; nothing in the picture's public view is an
//! engine-wide identifier.

use crate::catalogue::SizeClass;
use crate::field::Field;
use crate::geom::{point_segment_dist, polygons_overlap_interior, Circle, Rect, Shape, Vec2};
use crate::movement::wrap_heading;
use crate::unit::FittedSensor;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

/// Side of a discovery-grid square, metres (ref-6 §4.4).
pub const DISCOVERY_CELL: f64 = 40.0;

/// How far a sight line must pass into an occluder's interior to be
/// blocked, metres: through a polygon, the length of the chord; past a
/// disc, the depth. A numerical convention, not a rule: a sight line
/// that only touches an occluder (exactly in real arithmetic) must not be
/// blocked by rounding.
pub const SIGHT_EPSILON: f64 = 1e-9;

/// Tolerance on range (metres) and arc (radians) tests. A numerical
/// convention: range and arc boundaries are inclusive (ref-6 §1), and a
/// critical point computed to lie exactly on one can round a few ulps
/// outside.
pub const BOUNDARY_EPSILON: f64 = 1e-9;

/// A team, as the engine numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TeamId(pub u8);

/// An engine-wide unit identity. Never shown to a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitUid(pub u32);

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

/// One deployed unit as sensing sees the world.
#[derive(Clone, Debug, PartialEq)]
pub struct SeenUnit {
    /// Engine identity.
    pub uid: UnitUid,
    /// Owning team.
    pub team: TeamId,
    /// Centre.
    pub pos: Vec2,
    /// Heading.
    pub heading: f64,
    /// Velocity after the last movement step.
    pub velocity: Vec2,
    /// Footprint radius.
    pub radius: f64,
    /// Size class an observer sees.
    pub size: SizeClass,
    /// State.
    pub state: UnitState,
    /// Fitted sensors.
    pub sensors: Vec<FittedSensor>,
}

/// A scheduled launch pad's state this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadState {
    /// The pad disc.
    pub disc: Circle,
    /// Still closed.
    pub closed: bool,
}

/// What sensing looks at on one tick.
#[derive(Clone, Copy, Debug)]
pub struct World<'a> {
    /// The field.
    pub field: &'a Field,
    /// The field's discovery blocks.
    pub blocks: &'a FieldBlocks,
    /// Each gate's owning team, by gate index, `None` for an unused gate.
    pub gate_teams: &'a [Option<TeamId>],
    /// Every scheduled pad.
    pub pads: &'a [PadState],
    /// Every deployed unit, in any order.
    pub units: &'a [SeenUnit],
}

// ------------------------------------------------------------ blocks

/// The revealed geometry of one block.
#[derive(Clone, Debug, PartialEq)]
pub enum BlockShape {
    /// A polygon clipped to its square: the clipped vertices.
    Polygon(Vec<Vec2>),
    /// A circle clipped to its square.
    Disc {
        /// The circle.
        circle: Circle,
        /// The square it is clipped to.
        cell: Rect,
    },
}

/// One block of one obstacle.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Grid square `(column, row)`.
    pub cell: (i32, i32),
    /// Revealed geometry.
    pub shape: BlockShape,
    /// The obstacle's real exterior boundary within the closed square.
    pieces: Vec<Piece>,
}

/// Every obstacle's blocks, computed once per field.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldBlocks {
    /// `by_obstacle[k]` is obstacle `k`'s blocks in cell order.
    pub by_obstacle: Vec<Vec<Block>>,
}

impl FieldBlocks {
    /// Cuts every obstacle of `field` into blocks.
    pub fn new(field: &Field) -> Self {
        let by_obstacle = field
            .obstacles
            .iter()
            .map(|o| blocks_of(&o.shape))
            .collect();
        Self { by_obstacle }
    }
}

fn cell_rect(i: i32, j: i32) -> Rect {
    let c = DISCOVERY_CELL;
    Rect::from_corners(
        Vec2::new(f64::from(i) * c, f64::from(j) * c),
        Vec2::new(f64::from(i + 1) * c, f64::from(j + 1) * c),
    )
}

fn blocks_of(shape: &Shape) -> Vec<Block> {
    let b = shape.bounds();
    let c = DISCOVERY_CELL;
    let (i0, i1) = ((b.min.x / c).floor() as i32, (b.max.x / c).floor() as i32);
    let (j0, j1) = ((b.min.y / c).floor() as i32, (b.max.y / c).floor() as i32);
    let mut out = Vec::new();
    for i in i0..=i1 {
        for j in j0..=j1 {
            let cell = cell_rect(i, j);
            match shape {
                Shape::Polygon(poly) => {
                    let square = cell.to_polygon().expect("grid squares have area");
                    if !polygons_overlap_interior(poly, &square) {
                        continue;
                    }
                    let pieces = poly
                        .edges()
                        .filter_map(|(a, b)| clip_segment(a, b, &cell))
                        .map(|(a, b)| Piece::Seg(a, b))
                        .collect();
                    out.push(Block {
                        cell: (i, j),
                        shape: BlockShape::Polygon(clip_polygon(poly.vertices(), &cell)),
                        pieces,
                    });
                }
                Shape::Circle(circle) => {
                    if cell.dist_to_point(circle.centre) >= circle.radius {
                        continue;
                    }
                    out.push(Block {
                        cell: (i, j),
                        shape: BlockShape::Disc {
                            circle: *circle,
                            cell,
                        },
                        pieces: arcs_in(circle, &cell),
                    });
                }
            }
        }
    }
    out
}

/// The part of closed segment `ab` inside the closed rectangle, if any
/// (Liang–Barsky). A single touching point comes back as a zero-length
/// segment.
fn clip_segment(a: Vec2, b: Vec2, r: &Rect) -> Option<(Vec2, Vec2)> {
    let d = b - a;
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-d.x, a.x - r.min.x),
        (d.x, r.max.x - a.x),
        (-d.y, a.y - r.min.y),
        (d.y, r.max.y - a.y),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                lo = lo.max(t);
            } else {
                hi = hi.min(t);
            }
        }
    }
    (lo <= hi).then(|| (a + d * lo, a + d * hi))
}

/// A convex polygon clipped to a rectangle (Sutherland–Hodgman), with
/// repeated vertices removed.
fn clip_polygon(vertices: &[Vec2], r: &Rect) -> Vec<Vec2> {
    let mut poly: Vec<Vec2> = vertices.to_vec();
    let planes: [(Vec2, f64); 4] = [
        (Vec2::new(-1.0, 0.0), -r.min.x),
        (Vec2::new(1.0, 0.0), r.max.x),
        (Vec2::new(0.0, -1.0), -r.min.y),
        (Vec2::new(0.0, 1.0), r.max.y),
    ];
    for (n, k) in planes {
        let inside = |p: Vec2| p.dot(n) <= k;
        let mut out = Vec::new();
        for idx in 0..poly.len() {
            let cur = poly[idx];
            let prev = poly[(idx + poly.len() - 1) % poly.len()];
            let (ci, pi) = (inside(cur), inside(prev));
            if ci != pi {
                let t = (k - prev.dot(n)) / (cur - prev).dot(n);
                out.push(prev + (cur - prev) * t);
            }
            if ci {
                out.push(cur);
            }
        }
        poly = out;
        if poly.is_empty() {
            break;
        }
    }
    let mut dedup: Vec<Vec2> = Vec::new();
    for p in poly {
        if dedup.last().is_none_or(|q: &Vec2| q.dist(p) > 1e-12) {
            dedup.push(p);
        }
    }
    if dedup.len() > 1 && dedup[0].dist(dedup[dedup.len() - 1]) <= 1e-12 {
        dedup.pop();
    }
    dedup
}

fn in_closed_rect(p: Vec2, r: &Rect) -> bool {
    let e = BOUNDARY_EPSILON;
    p.x >= r.min.x - e && p.x <= r.max.x + e && p.y >= r.min.y - e && p.y <= r.max.y + e
}

/// The arcs of a circle inside a closed rectangle, plus isolated points of
/// tangency, as pieces.
fn arcs_in(c: &Circle, r: &Rect) -> Vec<Piece> {
    let mut angles: Vec<f64> = Vec::new();
    for (x, is_x) in [
        (r.min.x, true),
        (r.max.x, true),
        (r.min.y, false),
        (r.max.y, false),
    ] {
        let along = if is_x { c.centre.x } else { c.centre.y };
        let q = (x - along) / c.radius;
        if q.abs() <= 1.0 {
            let base = if is_x { q.acos() } else { q.asin() };
            if is_x {
                angles.push(base.rem_euclid(TAU));
                angles.push((-base).rem_euclid(TAU));
            } else {
                angles.push(base.rem_euclid(TAU));
                angles.push((PI - base).rem_euclid(TAU));
            }
        }
    }
    angles.sort_by(f64::total_cmp);
    angles.dedup();
    let point = |phi: f64| c.centre + Vec2::new(phi.cos(), phi.sin()) * c.radius;
    if angles.is_empty() {
        return if in_closed_rect(point(0.0), r) {
            vec![Piece::Arc {
                circle: *c,
                from: 0.0,
                span: TAU,
            }]
        } else {
            vec![]
        };
    }
    let mut out = Vec::new();
    for k in 0..angles.len() {
        let a = angles[k];
        let b = if k + 1 < angles.len() {
            angles[k + 1]
        } else {
            angles[0] + TAU
        };
        if in_closed_rect(point(a), r) {
            out.push(Piece::Arc {
                circle: *c,
                from: a,
                span: 0.0,
            });
        }
        if b > a && in_closed_rect(point((a + b) / 2.0), r) {
            out.push(Piece::Arc {
                circle: *c,
                from: a,
                span: b - a,
            });
        }
    }
    out
}

// ------------------------------------------------------- the machinery

/// A piece of boundary to look for: a closed segment, or an arc
/// `centre + r(cos φ, sin φ)` for φ from `from` to `from + span`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Seg(Vec2, Vec2),
    Arc {
        circle: Circle,
        from: f64,
        span: f64,
    },
}

impl Piece {
    fn point(&self, s: f64) -> Vec2 {
        match *self {
            Piece::Seg(a, b) => a + (b - a) * s,
            Piece::Arc { circle, from, span } => {
                let phi = from + span * s;
                circle.centre + Vec2::new(phi.cos(), phi.sin()) * circle.radius
            }
        }
    }

    fn bounds(&self) -> Rect {
        match *self {
            Piece::Seg(a, b) => Rect::from_corners(a, b),
            Piece::Arc { circle, .. } => {
                let r = Vec2::new(circle.radius, circle.radius);
                Rect::from_corners(circle.centre - r, circle.centre + r)
            }
        }
    }

    /// Parameters where the piece meets the line through `p` along `u`.
    fn line_hits(&self, p: Vec2, u: Vec2, out: &mut Vec<f64>) {
        match *self {
            Piece::Seg(a, b) => {
                let d = b - a;
                let den = u.cross(d);
                if den != 0.0 {
                    out.push(u.cross(p - a) / den);
                }
            }
            Piece::Arc { circle, .. } => {
                let ul = u.len();
                if ul == 0.0 {
                    return;
                }
                let c = circle.centre;
                let k = u.y * (c.x - p.x) - u.x * (c.y - p.y);
                let q = k / (circle.radius * ul);
                if q.abs() <= 1.0 {
                    let alpha = u.y.atan2(u.x);
                    self.push_angle(alpha + q.asin(), out);
                    self.push_angle(alpha + PI - q.asin(), out);
                }
            }
        }
    }

    /// Parameters where the piece meets the circle `(c, r)`.
    fn circle_hits(&self, c: Vec2, r: f64, out: &mut Vec<f64>) {
        match *self {
            Piece::Seg(a, b) => {
                let d = b - a;
                let qa = d.dot(d);
                if qa == 0.0 {
                    return;
                }
                let qb = 2.0 * d.dot(a - c);
                let qc = (a - c).dot(a - c) - r * r;
                let disc = qb * qb - 4.0 * qa * qc;
                if disc >= 0.0 {
                    let s = disc.sqrt();
                    out.push((-qb - s) / (2.0 * qa));
                    out.push((-qb + s) / (2.0 * qa));
                }
            }
            Piece::Arc { circle, .. } => {
                let dv = c - circle.centre;
                let dd = dv.len();
                let r0 = circle.radius;
                if dd == 0.0 || dd > r0 + r || dd < (r0 - r).abs() {
                    return;
                }
                let a = (r0 * r0 - r * r + dd * dd) / (2.0 * dd);
                let beta = dv.y.atan2(dv.x);
                let delta = (a / r0).clamp(-1.0, 1.0).acos();
                self.push_angle(beta + delta, out);
                self.push_angle(beta - delta, out);
            }
        }
    }

    fn push_angle(&self, phi: f64, out: &mut Vec<f64>) {
        if let Piece::Arc { from, span, .. } = *self {
            if span > 0.0 {
                out.push((phi - from).rem_euclid(TAU) / span);
            }
        }
    }
}

/// Something that blocks sight.
#[derive(Clone, Copy, Debug)]
enum Occ<'a> {
    Shape(&'a Shape),
    Disc(Circle),
}

impl Occ<'_> {
    fn bounds(&self) -> Rect {
        match self {
            Occ::Shape(s) => s.bounds(),
            Occ::Disc(c) => {
                let r = Vec2::new(c.radius, c.radius);
                Rect::from_corners(c.centre - r, c.centre + r)
            }
        }
    }

    /// Whether the open segment `ab` passes through the interior.
    fn blocks(&self, a: Vec2, b: Vec2) -> bool {
        match self {
            Occ::Disc(c) | Occ::Shape(Shape::Circle(c)) => {
                c.radius - point_segment_dist(c.centre, a, b) > SIGHT_EPSILON
            }
            Occ::Shape(Shape::Polygon(poly)) => {
                let d = b - a;
                let (mut lo, mut hi) = (0.0f64, 1.0f64);
                for (v0, v1) in poly.edges() {
                    let e = v1 - v0;
                    let n = Vec2::new(e.y, -e.x); // outward for positive winding
                    let num = (a - v0).dot(n);
                    let den = d.dot(n);
                    if den == 0.0 {
                        if num >= 0.0 {
                            return false;
                        }
                    } else {
                        let t = -num / den;
                        if den < 0.0 {
                            lo = lo.max(t);
                        } else {
                            hi = hi.min(t);
                        }
                    }
                }
                (hi - lo) * d.len() > SIGHT_EPSILON
            }
        }
    }
}

/// One sensor in the world.
#[derive(Clone, Copy, Debug)]
struct Eye {
    origin: Vec2,
    /// Heading of the arc's centre.
    direction: f64,
    range: f64,
    arc: f64,
}

impl Eye {
    fn of(pos: Vec2, heading: f64, s: &FittedSensor) -> Self {
        Self {
            origin: pos,
            direction: wrap_heading(heading + s.bearing),
            range: s.spec.range,
            arc: s.spec.arc,
        }
    }

    /// Range and arc tests (not line of sight).
    fn covers(&self, p: Vec2) -> bool {
        let v = p - self.origin;
        if v.len() > self.range + BOUNDARY_EPSILON {
            return false;
        }
        if self.arc >= TAU || v.len() == 0.0 {
            return true;
        }
        let f = Vec2::from_heading(self.direction);
        f.cross(v).atan2(f.dot(v)).abs() <= self.arc / 2.0 + BOUNDARY_EPSILON
    }

    fn clear(&self, p: Vec2, occ: &[Occ]) -> bool {
        occ.iter().all(|o| !o.blocks(self.origin, p))
    }

    /// Whether some point of the piece is sensed.
    fn sees_piece(&self, piece: &Piece, all: &[Occ]) -> bool {
        let pb = piece.bounds();
        if pb.dist_to_point(self.origin) > self.range + BOUNDARY_EPSILON {
            return false;
        }
        // Only occluders that can lie between the eye and the piece matter.
        let region = Rect::from_corners(
            Vec2::new(pb.min.x.min(self.origin.x), pb.min.y.min(self.origin.y)),
            Vec2::new(pb.max.x.max(self.origin.x), pb.max.y.max(self.origin.y)),
        );
        let occ: Vec<Occ> = all
            .iter()
            .copied()
            .filter(|o| {
                let b = o.bounds();
                b.min.x <= region.max.x
                    && b.max.x >= region.min.x
                    && b.min.y <= region.max.y
                    && b.max.y >= region.min.y
            })
            .collect();
        let o = self.origin;
        let mut s = vec![0.0, 1.0];
        if self.arc < TAU {
            for sign in [-1.0, 1.0] {
                let edge = Vec2::from_heading(self.direction + sign * self.arc / 2.0);
                piece.line_hits(o, edge, &mut s);
            }
        }
        piece.circle_hits(o, self.range, &mut s);
        for occluder in &occ {
            match occluder {
                Occ::Disc(c) | Occ::Shape(Shape::Circle(c)) => {
                    piece.circle_hits(c.centre, c.radius, &mut s);
                    let to = c.centre - o;
                    let d = to.len();
                    if d > c.radius {
                        let base = to.y.atan2(to.x);
                        let half = (c.radius / d).asin();
                        for a in [base - half, base + half] {
                            piece.line_hits(o, Vec2::new(a.cos(), a.sin()), &mut s);
                        }
                    }
                }
                Occ::Shape(Shape::Polygon(poly)) => {
                    for &v in poly.vertices() {
                        piece.line_hits(o, v - o, &mut s);
                    }
                    for (a, b) in poly.edges() {
                        piece.line_hits(a, b - a, &mut s);
                    }
                }
            }
        }
        s.retain(|x| x.is_finite() && (0.0..=1.0).contains(x));
        s.sort_by(f64::total_cmp);
        s.dedup();
        let mids: Vec<f64> = s.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect();
        s.iter().chain(&mids).any(|&t| {
            let p = piece.point(t);
            self.covers(p) && self.clear(p, &occ)
        })
    }
}

fn rect_pieces(r: &Rect) -> [Piece; 4] {
    let [a, b, c, d] = r.corners();
    [
        Piece::Seg(a, b),
        Piece::Seg(b, c),
        Piece::Seg(c, d),
        Piece::Seg(d, a),
    ]
}

fn circle_piece(c: Circle) -> Piece {
    Piece::Arc {
        circle: c,
        from: 0.0,
        span: TAU,
    }
}

// ---------------------------------------------------------- the picture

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
    /// The unit's team.
    pub team: TeamId,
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
    /// Its owning team.
    pub team: TeamId,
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

/// A discovery-grid square, `(column, row)`.
pub type Cell = (i32, i32);

/// A discovered obstacle: its team-local identity and the blocks found so
/// far, in cell order.
#[derive(Clone, Debug, PartialEq)]
pub struct KnownObstacle {
    /// Team-local identity.
    pub id: ObstacleId,
    /// Discovered blocks.
    pub blocks: Vec<(Cell, BlockShape)>,
}

type ObstacleKnowledge = (ObstacleId, BTreeMap<Cell, BlockShape>);

/// What a team knows (ruleset §6.1). Its `Debug` view shows only what
/// the accessors show: no engine identities.
#[derive(Clone, PartialEq)]
pub struct TeamPicture {
    team: TeamId,
    contacts: BTreeMap<UnitUid, Observation>,
    next_contact: u32,
    obstacles: BTreeMap<usize, ObstacleKnowledge>,
    next_obstacle: u32,
    gates: BTreeMap<usize, KnownGate>,
    pads: BTreeMap<(u64, u64), KnownPad>,
}

impl TeamPicture {
    /// An empty picture for `team`.
    pub fn new(team: TeamId) -> Self {
        Self {
            team,
            contacts: BTreeMap::new(),
            next_contact: 0,
            obstacles: BTreeMap::new(),
            next_obstacle: 0,
            gates: BTreeMap::new(),
            pads: BTreeMap::new(),
        }
    }

    /// The team whose picture this is.
    pub fn team(&self) -> TeamId {
        self.team
    }

    /// Every contact's last observation, by contact identity. Stale
    /// contacts stay, with the tick they were last seen.
    pub fn contacts(&self) -> Vec<Observation> {
        let mut v: Vec<Observation> = self.contacts.values().copied().collect();
        v.sort_by_key(|o| o.contact);
        v
    }

    /// Discovered obstacles by team-local identity, each with its blocks
    /// in cell order.
    pub fn obstacles(&self) -> Vec<KnownObstacle> {
        let mut v: Vec<KnownObstacle> = self
            .obstacles
            .values()
            .map(|(id, blocks)| KnownObstacle {
                id: *id,
                blocks: blocks.iter().map(|(c, s)| (*c, s.clone())).collect(),
            })
            .collect();
        v.sort_by_key(|x| x.id);
        v
    }
    /// Discovered enemy gates, in order of discovery tick then position.
    pub fn gates(&self) -> Vec<KnownGate> {
        let mut v: Vec<KnownGate> = self.gates.values().copied().collect();
        v.sort_by(|a, b| {
            a.tick
                .cmp(&b.tick)
                .then(a.area.min.x.total_cmp(&b.area.min.x))
                .then(a.area.min.y.total_cmp(&b.area.min.y))
        });
        v
    }

    /// Observed launch pads, by position.
    pub fn pads(&self) -> Vec<KnownPad> {
        self.pads.values().copied().collect()
    }

    fn knows_block(&self, k: usize, cell: (i32, i32)) -> bool {
        self.obstacles
            .get(&k)
            .is_some_and(|(_, b)| b.contains_key(&cell))
    }
}

impl std::fmt::Debug for TeamPicture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TeamPicture")
            .field("team", &self.team)
            .field("contacts", &self.contacts())
            .field("obstacles", &self.obstacles())
            .field("gates", &self.gates())
            .field("pads", &self.pads())
            .finish()
    }
}
fn pad_key(c: Vec2) -> (u64, u64) {
    (c.x.to_bits(), c.y.to_bits())
}

/// Builds `team`'s observations for `tick` from `world` and adds them to
/// `picture`. The result does not depend on the order of `world.units`.
pub fn sense(world: &World, picture: &mut TeamPicture, tick: u32) {
    let team = picture.team;
    let mut statics: Vec<Occ> = world
        .field
        .obstacles
        .iter()
        .map(|o| Occ::Shape(&o.shape))
        .collect();
    statics.extend(
        world
            .pads
            .iter()
            .filter(|p| p.closed)
            .map(|p| Occ::Disc(p.disc)),
    );
    let footprints: Vec<(UnitUid, Occ)> = world
        .units
        .iter()
        .filter(|u| u.state.blocks_vision())
        .map(|u| {
            (
                u.uid,
                Occ::Disc(Circle {
                    centre: u.pos,
                    radius: u.radius,
                }),
            )
        })
        .collect();
    let occluders = |ignore: &[UnitUid]| -> Vec<Occ> {
        let mut v = statics.clone();
        v.extend(
            footprints
                .iter()
                .filter(|(uid, _)| !ignore.contains(uid))
                .map(|(_, o)| *o),
        );
        v
    };

    let mut seen_units: BTreeSet<UnitUid> = BTreeSet::new();
    let mut new_blocks: BTreeMap<usize, BTreeSet<(i32, i32)>> = BTreeMap::new();
    let mut new_gates: BTreeSet<usize> = BTreeSet::new();
    let mut pads_closed: BTreeSet<(u64, u64)> = BTreeSet::new();
    let mut pads_open: BTreeSet<(u64, u64)> = BTreeSet::new();

    for me in world
        .units
        .iter()
        .filter(|u| u.team == team && u.state.senses())
    {
        let occ = occluders(&[me.uid]);
        for sensor in &me.sensors {
            let eye = Eye::of(me.pos, me.heading, sensor);
            for other in world.units.iter().filter(|u| u.team != team) {
                if seen_units.contains(&other.uid) || !eye.covers(other.pos) {
                    continue;
                }
                if eye.clear(other.pos, &occluders(&[me.uid, other.uid])) {
                    seen_units.insert(other.uid);
                }
            }
            for (k, blocks) in world.blocks.by_obstacle.iter().enumerate() {
                for b in blocks {
                    let already = picture.knows_block(k, b.cell)
                        || new_blocks.get(&k).is_some_and(|s| s.contains(&b.cell));
                    if !already && b.pieces.iter().any(|p| eye.sees_piece(p, &occ)) {
                        new_blocks.entry(k).or_default().insert(b.cell);
                    }
                }
            }
            for (gi, g) in world.field.gates.iter().enumerate() {
                let enemy = world
                    .gate_teams
                    .get(gi)
                    .copied()
                    .flatten()
                    .is_some_and(|t| t != team);
                if !enemy || picture.gates.contains_key(&gi) || new_gates.contains(&gi) {
                    continue;
                }
                if rect_pieces(&g.area).iter().any(|p| eye.sees_piece(p, &occ)) {
                    new_gates.insert(gi);
                }
            }
            for pad in world.pads {
                let key = pad_key(pad.disc.centre);
                if pad.closed {
                    if !pads_closed.contains(&key) && eye.sees_piece(&circle_piece(pad.disc), &occ)
                    {
                        pads_closed.insert(key);
                    }
                } else if picture
                    .pads
                    .get(&key)
                    .is_some_and(|p| p.seen_open.is_none())
                    && !pads_open.contains(&key)
                    && eye.sees_piece(&circle_piece(pad.disc), &occ)
                {
                    pads_open.insert(key);
                }
            }
        }
    }

    // Contacts: new identities in order of observed position, so nothing
    // depends on unit order or engine identity.
    let mut fresh: Vec<&SeenUnit> = world
        .units
        .iter()
        .filter(|u| seen_units.contains(&u.uid) && !picture.contacts.contains_key(&u.uid))
        .collect();
    fresh.sort_by(|a, b| {
        a.pos
            .x
            .total_cmp(&b.pos.x)
            .then(a.pos.y.total_cmp(&b.pos.y))
    });
    let mut ids: BTreeMap<UnitUid, ContactId> = BTreeMap::new();
    for u in fresh {
        ids.insert(u.uid, ContactId(picture.next_contact));
        picture.next_contact += 1;
    }
    for u in world.units.iter().filter(|u| seen_units.contains(&u.uid)) {
        let contact = picture
            .contacts
            .get(&u.uid)
            .map(|o| o.contact)
            .or_else(|| ids.get(&u.uid).copied())
            .expect("every seen unit has an identity");
        picture.contacts.insert(
            u.uid,
            Observation {
                contact,
                pos: u.pos,
                velocity: u.velocity,
                size: u.size,
                team: u.team,
                state: u.state,
                tick,
            },
        );
    }

    // Obstacles: new identities ordered by what the team itself now knows
    // (the first discovered cell, then that block's geometry).
    let mut fresh_obstacles: Vec<(usize, (i32, i32))> = new_blocks
        .iter()
        .filter(|(k, _)| !picture.obstacles.contains_key(k))
        .map(|(k, cells)| (*k, *cells.iter().next().expect("non-empty")))
        .collect();
    let key_of = |k: usize, cell: (i32, i32)| -> Vec<f64> {
        let b = world.blocks.by_obstacle[k]
            .iter()
            .find(|b| b.cell == cell)
            .expect("discovered block exists");
        match &b.shape {
            BlockShape::Polygon(vs) => vs.iter().flat_map(|v| [v.x, v.y]).collect(),
            BlockShape::Disc { circle, .. } => {
                vec![circle.centre.x, circle.centre.y, circle.radius]
            }
        }
    };
    fresh_obstacles.sort_by(|a, b| {
        a.1.cmp(&b.1).then_with(|| {
            let (ka, kb) = (key_of(a.0, a.1), key_of(b.0, b.1));
            ka.iter()
                .zip(&kb)
                .map(|(x, y)| x.total_cmp(y))
                .find(|o| o.is_ne())
                .unwrap_or(ka.len().cmp(&kb.len()))
        })
    });
    for (k, _) in fresh_obstacles {
        picture
            .obstacles
            .insert(k, (ObstacleId(picture.next_obstacle), BTreeMap::new()));
        picture.next_obstacle += 1;
    }
    for (k, cells) in new_blocks {
        let entry = &mut picture.obstacles.get_mut(&k).expect("registered").1;
        for cell in cells {
            let b = world.blocks.by_obstacle[k]
                .iter()
                .find(|b| b.cell == cell)
                .expect("discovered block exists");
            entry.insert(cell, b.shape.clone());
        }
    }

    for gi in new_gates {
        let team = world.gate_teams[gi].expect("enemy gate has a team");
        picture.gates.insert(
            gi,
            KnownGate {
                area: world.field.gates[gi].area,
                team,
                tick,
            },
        );
    }

    for pad in world.pads {
        let key = pad_key(pad.disc.centre);
        if pads_closed.contains(&key) {
            picture
                .pads
                .entry(key)
                .and_modify(|p| p.seen_closed = tick)
                .or_insert(KnownPad {
                    disc: pad.disc,
                    seen_closed: tick,
                    seen_open: None,
                });
        }
        if pads_open.contains(&key) {
            if let Some(p) = picture.pads.get_mut(&key) {
                p.seen_open = Some(tick);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{ComponentId, ComponentKind, Mount};
    use crate::unit::Rules;

    fn sensor(id: ComponentId, mount: Mount) -> FittedSensor {
        let rules = Rules::ref6();
        match rules.catalogue.component(id).kind {
            ComponentKind::Sensor(spec) => FittedSensor {
                spec,
                bearing: mount.offset(),
            },
            _ => unreachable!(),
        }
    }

    fn proximity() -> FittedSensor {
        FittedSensor {
            spec: Rules::ref6().catalogue.proximity,
            bearing: 0.0,
        }
    }

    fn unit(
        uid: u32,
        team: u8,
        x: f64,
        y: f64,
        heading: f64,
        sensors: Vec<FittedSensor>,
    ) -> SeenUnit {
        SeenUnit {
            uid: UnitUid(uid),
            team: TeamId(team),
            pos: Vec2::new(x, y),
            heading,
            velocity: Vec2::default(),
            radius: 8.0,
            size: SizeClass::M,
            state: UnitState::Active { protected: false },
            sensors,
        }
    }

    struct Scene {
        field: Field,
        blocks: FieldBlocks,
        gate_teams: Vec<Option<TeamId>>,
        pads: Vec<PadState>,
    }

    impl Scene {
        fn crossroads() -> Self {
            let field = Field::crossroads();
            let blocks = FieldBlocks::new(&field);
            Self {
                field,
                blocks,
                gate_teams: vec![Some(TeamId(0)), Some(TeamId(1)), None],
                pads: vec![],
            }
        }

        fn sense(&self, units: &[SeenUnit], picture: &mut TeamPicture, tick: u32) {
            let world = World {
                field: &self.field,
                blocks: &self.blocks,
                gate_teams: &self.gate_teams,
                pads: &self.pads,
                units,
            };
            sense(&world, picture, tick);
        }
    }

    fn cells(p: &TeamPicture) -> BTreeSet<(i32, i32)> {
        p.obstacles()
            .into_iter()
            .flat_map(|o| o.blocks.into_iter().map(|(c, _)| c))
            .collect()
    }

    #[test]
    fn crossroads_obstacle_1_has_twenty_blocks() {
        // 620..780 × 380..520: columns 15..19, rows 9..12. Row 13 starts at
        // y = 520, the obstacle's bottom edge: zero area, not a block.
        let s = Scene::crossroads();
        let b: Vec<(i32, i32)> = s.blocks.by_obstacle[0].iter().map(|b| b.cell).collect();
        let want: Vec<(i32, i32)> = (15..=19)
            .flat_map(|i| (9..=12).map(move |j| (i, j)))
            .collect();
        assert_eq!(b, want);
        // The block at (15, 9) is 620..640 × 380..400.
        match &s.blocks.by_obstacle[0][0].shape {
            BlockShape::Polygon(vs) => {
                let mut xs: Vec<f64> = vs.iter().map(|v| v.x).collect();
                let mut ys: Vec<f64> = vs.iter().map(|v| v.y).collect();
                xs.sort_by(f64::total_cmp);
                ys.sort_by(f64::total_cmp);
                assert_eq!((xs[0], xs[3], ys[0], ys[3]), (620.0, 640.0, 380.0, 400.0));
            }
            other => panic!("{other:?}"),
        }
    }

    /// The WI's acceptance case: a unit west of obstacle 1 discovers its
    /// west-face blocks and no others; the artificial grid edge at x = 640
    /// facing it discovers nothing.
    #[test]
    fn a_unit_west_of_obstacle_1_discovers_only_its_west_face_blocks() {
        let s = Scene::crossroads();
        let me = unit(
            1,
            0,
            500.0,
            450.0,
            0.0,
            vec![proximity(), sensor(ComponentId::S1, Mount::Front)],
        );
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me], &mut p, 0);
        let near: BTreeSet<(i32, i32)> = cells(&p)
            .into_iter()
            .filter(|&(i, j)| (15..=19).contains(&i) && (9..=12).contains(&j))
            .collect();
        let want: BTreeSet<(i32, i32)> = (9..=12).map(|j| (15, j)).collect();
        assert_eq!(near, want);
        // The obstacle has one team-local identity covering all four.
        let obs = p.obstacles();
        let with_15 = obs
            .iter()
            .filter(|o| o.blocks.iter().any(|(c, _)| c.0 == 15))
            .count();
        assert_eq!(with_15, 1);
    }

    /// Each sensor is tested alone: an S2 (260 m, front 120°) does not
    /// lend range to proximity (40 m, all round).
    #[test]
    fn a_long_sensor_does_not_lend_range_to_a_short_sensors_arc() {
        let s = Scene::crossroads();
        let me = unit(
            1,
            0,
            300.0,
            860.0,
            0.0,
            vec![proximity(), sensor(ComponentId::S2, Mount::Front)],
        );
        let behind_far = unit(2, 1, 200.0, 860.0, 0.0, vec![]); // 100 m behind
        let behind_near = unit(3, 1, 265.0, 860.0, 0.0, vec![]); // 35 m behind
        let ahead_far = unit(4, 1, 500.0, 860.0, 0.0, vec![]); // 200 m ahead
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me, behind_far, behind_near, ahead_far], &mut p, 3);
        let seen: Vec<Vec2> = p.contacts().iter().map(|o| o.pos).collect();
        assert_eq!(seen, vec![Vec2::new(265.0, 860.0), Vec2::new(500.0, 860.0)]);
        assert!(p.contacts().iter().all(|o| o.tick == 3));
    }

    #[test]
    fn range_and_arc_boundaries_are_inclusive() {
        let s = Scene::crossroads();
        let me = unit(
            1,
            0,
            300.0,
            860.0,
            0.0,
            vec![sensor(ComponentId::S1, Mount::Front)],
        );
        // Exactly 160 m ahead, and exactly on the arc's edge at 60°.
        let edge = Vec2::new(300.0, 860.0) + Vec2::from_heading(PI / 3.0) * 100.0;
        let a = unit(2, 1, 460.0, 860.0, 0.0, vec![]);
        let b = unit(3, 1, edge.x, edge.y, 0.0, vec![]);
        // Half a metre beyond range, on another bearing so it screens nothing.
        let beyond = Vec2::new(300.0, 860.0) + Vec2::from_heading(-0.5) * 160.5;
        let c = unit(4, 1, beyond.x, beyond.y, 0.0, vec![]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me, a, b, c], &mut p, 0);
        assert_eq!(p.contacts().len(), 2);
        assert!(p.contacts().iter().all(|o| o.pos != beyond));
    }

    #[test]
    fn units_and_closed_pads_block_sight_but_protected_units_do_not() {
        let mut s = Scene::crossroads();
        let me = unit(
            1,
            0,
            300.0,
            860.0,
            0.0,
            vec![sensor(ComponentId::S1, Mount::Front)],
        );
        let target = unit(2, 1, 400.0, 860.0, 0.0, vec![]);
        let screen = unit(3, 1, 350.0, 860.0, 0.0, vec![]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me.clone(), target.clone(), screen.clone()], &mut p, 0);
        // The screen is seen; the target behind it is not.
        assert_eq!(p.contacts().len(), 1);
        assert_eq!(p.contacts()[0].pos, Vec2::new(350.0, 860.0));
        // A protected screen blocks movement only.
        let mut prot = screen.clone();
        prot.state = UnitState::Active { protected: true };
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me.clone(), target.clone(), prot], &mut p, 0);
        assert_eq!(p.contacts().len(), 2);
        assert!(p
            .contacts()
            .iter()
            .any(|o| o.state == UnitState::Active { protected: true }));
        // A closed pad between them blocks; once open it does not.
        s.pads = vec![PadState {
            disc: Circle {
                centre: Vec2::new(350.0, 860.0),
                radius: 12.0,
            },
            closed: true,
        }];
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me.clone(), target.clone()], &mut p, 5);
        assert!(p.contacts().is_empty());
        assert_eq!(p.pads().len(), 1);
        assert_eq!((p.pads()[0].seen_closed, p.pads()[0].seen_open), (5, None));
        s.pads[0].closed = false;
        s.sense(&[me, target], &mut p, 9);
        assert_eq!(p.contacts().len(), 1);
        assert_eq!(p.pads()[0].seen_open, Some(9));
    }

    #[test]
    fn a_sight_line_that_only_grazes_an_occluder_is_not_blocked() {
        let s = Scene::crossroads();
        let me = unit(
            1,
            0,
            300.0,
            860.0,
            0.0,
            vec![sensor(ComponentId::S1, Mount::Front)],
        );
        // A stunned unit (blocks vision) whose footprint the sight line to
        // the target touches exactly.
        let mut graze = unit(3, 1, 350.0, 868.0, 0.0, vec![]);
        graze.state = UnitState::Stunned;
        let target = unit(2, 1, 400.0, 860.0, 0.0, vec![]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me.clone(), graze.clone(), target.clone()], &mut p, 0);
        assert_eq!(p.contacts().len(), 2);
        let mut deeper = graze;
        deeper.pos.y = 867.9;
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me, deeper, target], &mut p, 0);
        assert_eq!(p.contacts().len(), 1);
    }

    /// A block visible only through a 0.2 m gap between two stunned units is
    /// still discovered: the critical-point search finds it where sampling
    /// at any fixed spacing could miss it.
    #[test]
    fn a_block_seen_through_a_narrow_gap_is_discovered() {
        let s = Scene::crossroads();
        // Obstacle 1's west face is x = 620. Two discs of radius 8 at y =
        // 441.9 and 458.1 leave a 0.2 m gap on the line y = 450.
        let me = unit(
            1,
            0,
            560.0,
            450.0,
            0.0,
            vec![proximity(), sensor(ComponentId::S1, Mount::Front)],
        );
        let mut a = unit(2, 1, 600.0, 441.9, 0.0, vec![]);
        let mut b = unit(3, 1, 600.0, 458.1, 0.0, vec![]);
        a.state = UnitState::Stunned;
        b.state = UnitState::Stunned;
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me, a, b], &mut p, 0);
        assert!(cells(&p).contains(&(15, 11)));
    }

    #[test]
    fn a_circle_is_discovered_a_block_at_a_time() {
        // A disc of radius 30 at (700, 700): blocks in columns 16..18 and
        // rows 16..18. A unit due west sees the west half's blocks only.
        let mut s = Scene::crossroads();
        s.field.obstacles = vec![crate::field::Obstacle {
            number: 1,
            shape: Shape::Circle(Circle {
                centre: Vec2::new(700.0, 700.0),
                radius: 30.0,
            }),
        }];
        s.blocks = FieldBlocks::new(&s.field);
        let all: BTreeSet<(i32, i32)> = s.blocks.by_obstacle[0].iter().map(|b| b.cell).collect();
        assert_eq!(all.len(), 9);
        let me = unit(
            1,
            0,
            600.0,
            700.0,
            0.0,
            vec![sensor(ComponentId::S1, Mount::Front)],
        );
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me], &mut p, 0);
        let got = cells(&p);
        assert!(got.iter().all(|&(i, _)| i <= 17), "{got:?}");
        assert!(got.contains(&(16, 17)));
        assert!(!got.contains(&(18, 17)));
    }

    #[test]
    fn enemy_gates_are_discovered_and_own_and_unused_gates_are_not() {
        let s = Scene::crossroads();
        // Near gate 2 (team 1) and gate 3 (unused).
        let me = unit(
            1,
            0,
            1100.0,
            450.0,
            0.0,
            vec![sensor(ComponentId::S1, Mount::Front)],
        );
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me], &mut p, 7);
        assert_eq!(
            p.gates(),
            vec![KnownGate {
                area: s.field.gates[1].area,
                team: TeamId(1),
                tick: 7
            }]
        );
    }

    #[test]
    fn protected_and_stunned_units_do_not_sense() {
        let s = Scene::crossroads();
        let mut me = unit(1, 0, 300.0, 860.0, 0.0, vec![proximity()]);
        let other = unit(2, 1, 320.0, 860.0, 0.0, vec![]);
        for state in [
            UnitState::Active { protected: true },
            UnitState::Stunned,
            UnitState::Disabled,
        ] {
            me.state = state;
            let mut p = TeamPicture::new(TeamId(0));
            s.sense(&[me.clone(), other.clone()], &mut p, 0);
            assert!(p.contacts().is_empty(), "{state:?}");
        }
    }

    #[test]
    fn contacts_keep_their_identity_and_go_stale() {
        let s = Scene::crossroads();
        let me = unit(1, 0, 300.0, 860.0, 0.0, vec![proximity()]);
        let mut a = unit(2, 1, 320.0, 860.0, 0.0, vec![]);
        let b = unit(3, 1, 300.0, 885.0, 0.0, vec![]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me.clone(), a.clone(), b.clone()], &mut p, 1);
        // Identities by position: x first, so b (x 300) is 0 and a is 1.
        let c = p.contacts();
        assert_eq!(
            (c[0].pos, c[0].contact),
            (Vec2::new(300.0, 885.0), ContactId(0))
        );
        assert_eq!(
            (c[1].pos, c[1].contact),
            (Vec2::new(320.0, 860.0), ContactId(1))
        );
        // a moves out of range; b stays. a's contact is stale at tick 1.
        a.pos = Vec2::new(400.0, 860.0);
        s.sense(&[me, a, b], &mut p, 2);
        let c = p.contacts();
        assert_eq!((c[0].contact, c[0].tick), (ContactId(0), 2));
        assert_eq!(
            (c[1].contact, c[1].tick, c[1].pos),
            (ContactId(1), 1, Vec2::new(320.0, 860.0))
        );
    }

    /// The WI's fairness case: the picture is the same whatever order the
    /// units are listed in.
    #[test]
    fn the_team_picture_does_not_depend_on_unit_order() {
        let mut s = Scene::crossroads();
        s.pads = vec![PadState {
            disc: Circle {
                centre: Vec2::new(1215.0, 405.0),
                radius: 12.0,
            },
            closed: true,
        }];
        let units = [
            unit(
                1,
                0,
                500.0,
                450.0,
                0.0,
                vec![proximity(), sensor(ComponentId::S1, Mount::Front)],
            ),
            unit(
                2,
                0,
                1000.0,
                380.0,
                0.0,
                vec![proximity(), sensor(ComponentId::S2, Mount::Front)],
            ),
            unit(
                3,
                0,
                1000.0,
                600.0,
                0.3,
                vec![proximity(), sensor(ComponentId::S3, Mount::Front)],
            ),
            unit(4, 1, 590.0, 470.0, PI, vec![proximity()]),
            unit(5, 1, 1050.0, 450.0, PI, vec![proximity()]),
            unit(6, 1, 1000.0, 760.0, PI, vec![proximity()]),
            unit(7, 1, 600.0, 540.0, PI, vec![proximity()]),
        ];
        let run = |order: &[usize]| {
            let list: Vec<SeenUnit> = order.iter().map(|&i| units[i].clone()).collect();
            let mut p = TeamPicture::new(TeamId(0));
            for tick in 0..3 {
                s.sense(&list, &mut p, tick);
            }
            p
        };
        let first = run(&[0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(first.contacts().len(), 4);
        assert!(first.obstacles().len() >= 3);
        assert_eq!(first.gates().len(), 1);
        assert_eq!(first.pads().len(), 1);
        for order in [
            [6, 5, 4, 3, 2, 1, 0],
            [3, 0, 6, 1, 5, 2, 4],
            [2, 4, 1, 6, 0, 3, 5],
        ] {
            assert_eq!(run(&order), first, "{order:?}");
        }
    }
}
