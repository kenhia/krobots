//! Sensing, obstacle discovery by block, gate discovery, launch-pad
//! observations and the team picture (ref-7 §2.1, §4.4; ruleset v8 §6, §7).
//!
//! **Sensors.** Each sensor is tested alone: a point is sensed by a sensor
//! when it is within the sensor's range, inside its arc and in clear line
//! of sight from the sensing unit's centre (ref-7 §4.4). A long sensor
//! never lends its range to a short sensor's arc.
//!
//! **Line of sight** (ref-7 §4.4 [council], S1). A sight line is blocked
//! when its open segment passes through the interior of a static obstacle,
//! a closed launch pad, or the footprint of an active unprotected or
//! stunned unit, other than the observer and, when observing a unit, the
//! observed one. Touching a boundary does not block (see
//! [`SIGHT_EPSILON`]).
//!
//! **Discovery.** Static obstacles are cut into blocks by the 40 m grid
//! anchored at the origin. A block is discovered when some point of the
//! obstacle's real exterior boundary lying in that block's square is
//! sensed. Grid edges are not boundary. Visibility along a boundary piece
//! can only change where the piece meets the range circle, an arc edge, a
//! sight line through an occluder's vertex or tangent, or an occluder's
//! boundary, so testing those parameters and the midpoints between them
//! decides the piece exactly, with no sampling. Tangencies within
//! [`BOUNDARY_EPSILON`] count as one event, so an inclusive boundary point
//! is not lost to rounding (N6). Gates and closed pads use the same
//! machinery on their boundaries: from outside a region, the visible set is
//! star-shaped about the observer, so if any point of a region is sensed,
//! so is a point of its boundary; from inside, the observer's own position
//! is sensed (N12).
//!
//! **The boundary with teams.** Everything here that knows engine
//! identities — the [`TeamPicture`] with its identity maps and counters,
//! the world snapshot and [`sense`] — is private to the simulation crate.
//! A controller sees a [`Picture`]: plain observation records with
//! team-local contact, obstacle and team labels, and nothing else (N3).
//! An obstacle block publishes its clipped geometry; a curved block
//! publishes points on its arcs and the straight chords where the grid cut
//! it, never the parent circle (N4).

use crate::catalogue::SizeClass;
use crate::field::Field;
use crate::geom::{point_segment_dist, polygons_overlap_interior, Circle, Rect, Shape, Vec2};
use crate::hash::Fnv;
use crate::movement::wrap_heading;
use crate::unit::FittedSensor;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

/// Side of a discovery-grid square, metres (ref-7 §4.4).
pub const DISCOVERY_CELL: f64 = 40.0;

/// How far a sight line must pass into an occluder's interior to be
/// blocked, metres: through a polygon, the length of the chord; past a
/// disc, the depth. A numerical convention, not a rule: a sight line
/// that only touches an occluder (exactly in real arithmetic) must not be
/// blocked by rounding.
pub const SIGHT_EPSILON: f64 = 1e-9;

/// Tolerance on range (metres) and arc (radians) tests, and on tangencies
/// when finding critical points (metres). A numerical convention: range
/// and arc boundaries are inclusive (ref-7 §1), and a point computed to lie
/// exactly on one can round a few ulps outside.
pub const BOUNDARY_EPSILON: f64 = 1e-9;

/// A team, as the engine knows it: the number of the gate it holds.
/// Never shown to a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TeamId(pub(crate) u32);

/// A team as one observing team labels it. `TeamLabel(0)` is always the
/// observer's own team; other teams are numbered from 1 in the order the
/// observer first saw them (N5). Labels disclose no gate, gate-array
/// position or assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TeamLabel(pub u8);

/// An engine-wide unit identity. Never shown to a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct UnitUid(pub(crate) u64);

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

    fn code(self) -> u64 {
        match self {
            UnitState::Active { protected: false } => 0,
            UnitState::Active { protected: true } => 1,
            UnitState::Stunned => 2,
            UnitState::Disabled => 3,
        }
    }
}

/// One deployed unit as sensing sees the world.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeenUnit {
    pub(crate) uid: UnitUid,
    pub(crate) team: TeamId,
    pub(crate) pos: Vec2,
    pub(crate) heading: f64,
    pub(crate) velocity: Vec2,
    pub(crate) radius: f64,
    pub(crate) size: SizeClass,
    pub(crate) state: UnitState,
    pub(crate) sensors: Vec<FittedSensor>,
}

/// A scheduled launch pad's state this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PadState {
    pub(crate) disc: Circle,
    pub(crate) closed: bool,
}

/// What sensing looks at on one tick.
#[derive(Clone, Copy, Debug)]
pub(crate) struct World<'a> {
    pub(crate) field: &'a Field,
    pub(crate) blocks: &'a FieldBlocks,
    /// Each gate's owning team, aligned with `field.gates`; `None` for an
    /// unused gate.
    pub(crate) gate_teams: &'a [Option<TeamId>],
    pub(crate) pads: &'a [PadState],
    pub(crate) units: &'a [SeenUnit],
}

// ------------------------------------------------------------ blocks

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

impl BlockShape {
    fn hash_into(&self, h: &mut Fnv) {
        match self {
            BlockShape::Polygon(vs) => {
                h.word(0);
                h.len(vs.len());
                vs.iter().for_each(|&v| h.vec(v));
            }
            BlockShape::Round { arcs, chords } => {
                h.word(1);
                h.len(arcs.len());
                for a in arcs {
                    h.vec(a.from);
                    h.vec(a.mid);
                    h.vec(a.to);
                }
                h.len(chords.len());
                for &(a, b) in chords {
                    h.vec(a);
                    h.vec(b);
                }
            }
        }
    }

    /// Every number published, in canonical order: the tie-break key for
    /// new obstacle identities (N10).
    fn numbers(&self) -> Vec<f64> {
        let mut out = Vec::new();
        match self {
            BlockShape::Polygon(vs) => {
                out.push(0.0);
                out.extend(vs.iter().flat_map(|v| [v.x, v.y]));
            }
            BlockShape::Round { arcs, chords } => {
                out.push(1.0);
                for a in arcs {
                    out.extend([a.from.x, a.from.y, a.mid.x, a.mid.y, a.to.x, a.to.y]);
                }
                for (a, b) in chords {
                    out.extend([a.x, a.y, b.x, b.y]);
                }
            }
        }
        out
    }
}

/// One block of one obstacle.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Block {
    /// Grid square `(column, row)`.
    pub(crate) cell: Cell,
    /// Revealed geometry.
    pub(crate) shape: BlockShape,
    /// The obstacle's real exterior boundary within the closed square.
    pieces: Vec<Piece>,
}

/// Every obstacle's blocks, computed once per field and keyed by obstacle
/// number, so nothing depends on the order obstacles are listed in.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FieldBlocks {
    /// Obstacle number to its blocks in cell order.
    pub(crate) by_obstacle: BTreeMap<u32, Vec<Block>>,
}

impl FieldBlocks {
    /// Cuts every obstacle of `field` into blocks. Obstacle numbers are
    /// unique in a valid field.
    pub(crate) fn new(field: &Field) -> Self {
        let by_obstacle = field
            .obstacles
            .iter()
            .map(|o| (o.number, blocks_of(&o.shape)))
            .collect();
        Self { by_obstacle }
    }

    fn block(&self, number: u32, cell: Cell) -> &Block {
        self.by_obstacle[&number]
            .iter()
            .find(|b| b.cell == cell)
            .expect("discovered block exists")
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
                    let pieces = arcs_in(circle, &cell);
                    let arcs = pieces
                        .iter()
                        .map(|p| ArcPiece {
                            from: p.point(0.0),
                            mid: p.point(0.5),
                            to: p.point(1.0),
                        })
                        .collect();
                    let chords = rect_pieces(&cell)
                        .iter()
                        .filter_map(|p| match *p {
                            Piece::Seg(a, b) => chord_in_disc(a, b, circle),
                            Piece::Arc { .. } => None,
                        })
                        .collect();
                    out.push(Block {
                        cell: (i, j),
                        shape: BlockShape::Round { arcs, chords },
                        pieces,
                    });
                }
            }
        }
    }
    out
}

/// The part of segment `ab` inside the closed disc, if it has length.
fn chord_in_disc(a: Vec2, b: Vec2, c: &Circle) -> Option<(Vec2, Vec2)> {
    let d = b - a;
    let dd = d.dot(d);
    let s0 = (c.centre - a).dot(d) / dd;
    let h = (c.centre - (a + d * s0)).len();
    if h >= c.radius {
        return None;
    }
    let half = (c.radius * c.radius - h * h).sqrt() / dd.sqrt();
    let (lo, hi) = ((s0 - half).max(0.0), (s0 + half).min(1.0));
    (hi > lo).then(|| (a + d * lo, a + d * hi))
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
        // A whole circle is two semicircles, so every published arc has
        // three distinct points (P4).
        return if in_closed_rect(point(0.0), r) {
            vec![
                Piece::Arc {
                    circle: *c,
                    from: 0.0,
                    span: PI,
                },
                Piece::Arc {
                    circle: *c,
                    from: PI,
                    span: PI,
                },
            ]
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
        let next_is_arc = b > a && in_closed_rect(point((a + b) / 2.0), r);
        let prev_b = if k > 0 {
            angles[k - 1]
        } else {
            angles[angles.len() - 1] - TAU
        };
        let prev_is_arc = a > prev_b && in_closed_rect(point((prev_b + a) / 2.0), r);
        // An isolated point of tangency, where no arc on either side lies in
        // the square.
        if in_closed_rect(point(a), r) && !next_is_arc && !prev_is_arc {
            out.push(Piece::Arc {
                circle: *c,
                from: a,
                span: 0.0,
            });
        }
        if next_is_arc {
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

    /// Parameters where the piece meets the line through `p` along `u`. A
    /// line tangent to an arc within [`BOUNDARY_EPSILON`] meets it once.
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
                let k = (u.y * (c.x - p.x) - u.x * (c.y - p.y)) / ul;
                if k.abs() > circle.radius + BOUNDARY_EPSILON {
                    return;
                }
                let q = (k / circle.radius).clamp(-1.0, 1.0);
                let alpha = u.y.atan2(u.x);
                self.push_angle(alpha + q.asin(), out);
                self.push_angle(alpha + PI - q.asin(), out);
            }
        }
    }

    /// Parameters where the piece meets the circle `(c, r)`. A tangency
    /// within [`BOUNDARY_EPSILON`] is one event (N6).
    fn circle_hits(&self, c: Vec2, r: f64, out: &mut Vec<f64>) {
        match *self {
            Piece::Seg(a, b) => {
                let d = b - a;
                let dd = d.dot(d);
                if dd == 0.0 {
                    return;
                }
                // Project the centre onto the line; the closest distance
                // decides, not a discriminant that rounding can push below
                // zero at an exact tangency.
                let s0 = (c - a).dot(d) / dd;
                let h = (c - (a + d * s0)).len();
                if h > r + BOUNDARY_EPSILON {
                    return;
                }
                out.push(s0);
                if h < r {
                    let half = ((r - h) * (r + h)).sqrt() / dd.sqrt();
                    out.push(s0 - half);
                    out.push(s0 + half);
                }
            }
            Piece::Arc { circle, .. } => {
                let dv = c - circle.centre;
                let dd = dv.len();
                let r0 = circle.radius;
                let e = BOUNDARY_EPSILON;
                if dd == 0.0 || dd > r0 + r + e || dd < (r0 - r).abs() - e {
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
        s.retain(|x| x.is_finite());
        for x in s.iter_mut() {
            // A parameter a rounding error outside the piece is its end.
            *x = x.clamp(0.0, 1.0);
        }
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

impl Observation {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.contact.0));
        h.vec(self.pos);
        h.vec(self.velocity);
        h.word(self.size as u64);
        h.word(u64::from(self.team.0));
        h.word(self.state.code());
        h.word(u64::from(self.tick));
    }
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

impl FiringReveal {
    /// The canonical order (ruleset v10 §6.1 [council]): "by delivery tick,
    /// then by its disclosed contents: launch tick, launch x, launch y".
    /// The delivery tick is the firing tick plus one, so the firing tick
    /// stands for both.
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        self.tick
            .cmp(&other.tick)
            .then(pos_order(self.pos, other.pos))
    }

    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.vec(self.pos);
    }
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

impl HitReport {
    /// The canonical order (ruleset v10 §6.1 [council]): "by delivery tick,
    /// then by its disclosed contents: launch tick, launch x, launch y, and,
    /// for hit reports, friendly roster position." The delivery tick is the
    /// impact tick plus one, so the impact tick stands for it.
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        self.impact_tick
            .cmp(&other.impact_tick)
            .then(self.launch_tick.cmp(&other.launch_tick))
            .then(pos_order(self.launch_pos, other.launch_pos))
            .then(self.roster_index.cmp(&other.roster_index))
    }

    fn hash_into(&self, h: &mut Fnv) {
        h.len(self.roster_index);
        h.word(u64::from(self.impact_tick));
        h.word(u64::from(self.launch_tick));
        h.vec(self.launch_pos);
    }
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

impl Broadcast {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.len(self.teams.len());
        for (label, cells) in &self.teams {
            h.word(u64::from(label.0));
            h.len(cells.len());
            for c in cells {
                h.word(u64::from(c.row));
                h.word(u64::from(c.column));
            }
        }
    }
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

type ObstacleKnowledge = (ObstacleId, BTreeMap<Cell, BlockShape>);

/// What a team knows (ruleset §6.1), with the engine's identity maps that
/// keep it consistent from tick to tick. Private to the simulation crate.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TeamPicture {
    team: TeamId,
    /// The team-local tie-break key (ruleset v9 §6.1 [council]): derived
    /// from the segment seed and the observing team, never shown.
    salt: u64,
    contacts: BTreeMap<UnitUid, Observation>,
    next_contact: u32,
    /// Obstacle number to what the team knows of it.
    obstacles: BTreeMap<u32, ObstacleKnowledge>,
    next_obstacle: u32,
    gates: BTreeMap<TeamId, KnownGate>,
    pads: BTreeMap<(u64, u64), KnownPad>,
    labels: BTreeMap<TeamId, TeamLabel>,
    /// Combat observations recorded in step 7 and not yet delivered, each in
    /// canonical order.
    pending_reveals: Vec<FiringReveal>,
    pending_reports: Vec<HitReport>,
    /// Combat observations delivered so far, in canonical order.
    reveals: Vec<FiringReveal>,
    reports: Vec<HitReport>,
    /// Arena broadcasts received, oldest first. They are made and delivered
    /// in step 2 of their own tick, so none is ever pending.
    broadcasts: Vec<Broadcast>,
}

impl TeamPicture {
    /// An empty picture for `team`, with a zero tie-break salt.
    pub(crate) fn new(team: TeamId) -> Self {
        Self::salted(team, 0)
    }

    /// The salt, for the segment's tests of its derivation.
    #[cfg(test)]
    pub(crate) fn salt(&self) -> u64 {
        self.salt
    }

    /// Where `hidden` ranks among otherwise-indistinguishable observations
    /// in this picture (lower first), for the segment's tests.
    #[cfg(test)]
    pub(crate) fn tiebreak_rank(&self, hidden: u64) -> u64 {
        tiebreak(self.salt, hidden)
    }

    /// An empty picture for `team` whose otherwise-indistinguishable
    /// observations are ordered by `salt` (see [`tiebreak`]).
    pub(crate) fn salted(team: TeamId, salt: u64) -> Self {
        let mut labels = BTreeMap::new();
        labels.insert(team, TeamLabel(0));
        Self {
            team,
            salt,
            contacts: BTreeMap::new(),
            next_contact: 0,
            obstacles: BTreeMap::new(),
            next_obstacle: 0,
            gates: BTreeMap::new(),
            pads: BTreeMap::new(),
            labels,
            pending_reveals: Vec::new(),
            pending_reports: Vec::new(),
            reveals: Vec::new(),
            reports: Vec::new(),
            broadcasts: Vec::new(),
        }
    }

    /// The controller-visible view.
    pub(crate) fn view(&self) -> Picture {
        Picture {
            contacts: self.contacts(),
            obstacles: self.obstacles(),
            gates: self.gates(),
            pads: self.pads(),
            teams_seen: self.labels.len() - 1,
            reveals: self.reveals.clone(),
            hit_reports: self.reports.clone(),
            broadcasts: self.broadcasts.clone(),
        }
    }

    /// Brings `view`, an earlier [`TeamPicture::view`] of this picture, up
    /// to date. The combat histories only grow, so only their new entries
    /// are copied rather than the whole history every tick.
    pub(crate) fn refresh_view(&self, view: &mut Picture) {
        view.contacts = self.contacts();
        view.obstacles = self.obstacles();
        view.gates = self.gates();
        view.pads = self.pads();
        view.teams_seen = self.labels.len() - 1;
        let have = view.reveals.len();
        view.reveals.extend_from_slice(&self.reveals[have..]);
        let have = view.hit_reports.len();
        view.hit_reports.extend_from_slice(&self.reports[have..]);
        let have = view.broadcasts.len();
        view.broadcasts.extend_from_slice(&self.broadcasts[have..]);
    }

    /// The team labels this picture has assigned, by engine team.
    #[cfg(test)]
    pub(crate) fn labels(&self) -> &BTreeMap<TeamId, TeamLabel> {
        &self.labels
    }

    /// The broadcast history, for hash tests.
    #[cfg(test)]
    pub(crate) fn broadcasts_mut(&mut self) -> &mut Vec<Broadcast> {
        &mut self.broadcasts
    }

    /// Receives one arena broadcast (ruleset v10 §9.3 and §6.1 [council]).
    /// `occupancy` is every team with an active unit and its distinct
    /// occupied cells in row-major order, in any team order. Teams this
    /// picture has not labelled yet get new labels "in lexicographic order
    /// of their complete ordered lists of occupied cells", identical lists
    /// falling back to the observing-team-local tie-break. Call after this
    /// tick's ordinary sensing, which labels first. A broadcast allocates
    /// no contact and changes no observation.
    pub(crate) fn receive_broadcast(
        &mut self,
        tick: u32,
        occupancy: &[(TeamId, Vec<BroadcastCell>)],
    ) {
        let salt = self.salt;
        let mut fresh: Vec<&(TeamId, Vec<BroadcastCell>)> = occupancy
            .iter()
            .filter(|(t, _)| !self.labels.contains_key(t))
            .collect();
        fresh.sort_by(|a, b| {
            a.1.cmp(&b.1)
                .then(tiebreak(salt, u64::from(a.0 .0)).cmp(&tiebreak(salt, u64::from(b.0 .0))))
        });
        for (t, _) in fresh {
            let label = TeamLabel(u8::try_from(self.labels.len()).expect("at most five teams"));
            self.labels.insert(*t, label);
        }
        let mut teams: Vec<(TeamLabel, Vec<BroadcastCell>)> = occupancy
            .iter()
            .map(|(t, cells)| (self.labels[t], cells.clone()))
            .collect();
        teams.sort_by_key(|(label, _)| *label);
        self.broadcasts.push(Broadcast { tick, teams });
    }

    /// Records combat observations for delivery at the next observation
    /// step (ruleset v10 §10.1 step 7), in canonical order whatever order
    /// they are given in.
    pub(crate) fn record_combat(&mut self, reveals: &[FiringReveal], reports: &[HitReport]) {
        self.pending_reveals.extend_from_slice(reveals);
        self.pending_reveals.sort_by(FiringReveal::order);
        self.pending_reports.extend_from_slice(reports);
        self.pending_reports.sort_by(HitReport::order);
    }

    /// Delivers every recorded combat observation (ruleset v10 §6.1
    /// [council]: "Events from tick `t` become available together in step 2
    /// of tick `t + 1`"). Everything pending was recorded on the previous
    /// tick, so appending keeps each history ordered by delivery tick.
    pub(crate) fn deliver_combat(&mut self) {
        self.reveals.append(&mut self.pending_reveals);
        self.reports.append(&mut self.pending_reports);
    }

    /// Combat observations recorded and not yet delivered.
    pub(crate) fn pending_combat(&self) -> (&[FiringReveal], &[HitReport]) {
        (&self.pending_reveals, &self.pending_reports)
    }

    /// For the hash-coverage tests: mutable handles on the pending reveals,
    /// pending reports, delivered reveals and delivered reports.
    #[cfg(test)]
    pub(crate) fn combat_mut(
        &mut self,
    ) -> (
        &mut Vec<FiringReveal>,
        &mut Vec<HitReport>,
        &mut Vec<FiringReveal>,
        &mut Vec<HitReport>,
    ) {
        (
            &mut self.pending_reveals,
            &mut self.pending_reports,
            &mut self.reveals,
            &mut self.reports,
        )
    }

    pub(crate) fn contacts(&self) -> Vec<Observation> {
        let mut v: Vec<Observation> = self.contacts.values().copied().collect();
        v.sort_by_key(|o| o.contact);
        v
    }

    pub(crate) fn obstacles(&self) -> Vec<KnownObstacle> {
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

    pub(crate) fn gates(&self) -> Vec<KnownGate> {
        let mut v: Vec<KnownGate> = self.gates.values().copied().collect();
        v.sort_by_key(|g| g.team);
        v
    }

    pub(crate) fn pads(&self) -> Vec<KnownPad> {
        self.pads.values().copied().collect()
    }

    fn knows_block(&self, number: u32, cell: Cell) -> bool {
        self.obstacles
            .get(&number)
            .is_some_and(|(_, b)| b.contains_key(&cell))
    }

    /// Hashes the whole picture: every record, every identity association
    /// and counter, with collection lengths (N8).
    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.team.0));
        h.word(self.salt);
        h.len(self.contacts.len());
        for (uid, o) in &self.contacts {
            h.word(uid.0);
            o.hash_into(h);
        }
        h.word(u64::from(self.next_contact));
        h.len(self.obstacles.len());
        for (number, (id, blocks)) in &self.obstacles {
            h.word(u64::from(*number));
            h.word(u64::from(id.0));
            h.len(blocks.len());
            for (cell, shape) in blocks {
                h.int(i64::from(cell.0));
                h.int(i64::from(cell.1));
                shape.hash_into(h);
            }
        }
        h.word(u64::from(self.next_obstacle));
        h.len(self.gates.len());
        for (team, g) in &self.gates {
            h.word(u64::from(team.0));
            h.rect(g.area);
            h.word(u64::from(g.team.0));
            h.word(u64::from(g.tick));
        }
        h.len(self.pads.len());
        for p in self.pads.values() {
            h.vec(p.disc.centre);
            h.f(p.disc.radius);
            h.word(u64::from(p.seen_closed));
            h.word(p.seen_open.map_or(u64::MAX, u64::from));
        }
        h.len(self.labels.len());
        for (team, label) in &self.labels {
            h.word(u64::from(team.0));
            h.word(u64::from(label.0));
        }
        // Pending and delivered combat observations (ruleset v10 §10.3
        // [council]: "Include pending and delivered observations").
        for list in [&self.pending_reveals, &self.reveals] {
            h.len(list.len());
            list.iter().for_each(|r| r.hash_into(h));
        }
        for list in [&self.pending_reports, &self.reports] {
            h.len(list.len());
            list.iter().for_each(|r| r.hash_into(h));
        }
        h.len(self.broadcasts.len());
        self.broadcasts.iter().for_each(|b| b.hash_into(h));
    }
}

fn pad_key(c: Vec2) -> (u64, u64) {
    (c.x.to_bits(), c.y.to_bits())
}

fn pos_order(a: Vec2, b: Vec2) -> std::cmp::Ordering {
    a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y))
}

/// What a team-label key point is: a unit's centre sorts before a gate's
/// minimum corner at the same coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SeenKind {
    UnitCentre,
    GateCorner,
}

/// An observed key for ordering new identities (ruleset v8 §6.1 [agreed],
/// v9 §6.1 [council]): position first, then a unit centre before a gate
/// corner, then the observable state and chassis size. Two units disabled
/// at the same point on different ticks can share a centre (R8), and then
/// state and size are what an observer can tell them apart by.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SeenKey {
    pos: Vec2,
    kind: SeenKind,
    state: u64,
    size: u64,
}

impl SeenKey {
    fn unit(u: &SeenUnit) -> Self {
        Self {
            pos: u.pos,
            kind: SeenKind::UnitCentre,
            state: u.state.code(),
            size: u.size as u64,
        }
    }

    fn gate(corner: Vec2) -> Self {
        Self {
            pos: corner,
            kind: SeenKind::GateCorner,
            state: 0,
            size: 0,
        }
    }

    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        pos_order(self.pos, other.pos)
            .then(self.kind.cmp(&other.kind))
            .then(self.state.cmp(&other.state))
            .then(self.size.cmp(&other.size))
    }
}

/// The last resort when everything observable ties (ruleset v9 §6.1
/// [council]): "use a reproducible, observing-team-local tie-break
/// independent of collection order. No underlying engine identity is
/// disclosed." A hash of the observing team's salt and the hidden
/// identity: reproducible for the same segment, different for each
/// observing team, and independent of the order anything is held in. The
/// rank is private to the observing team's picture. Controllers receive
/// only the resulting local identities. The ordering does not follow the
/// numerical order of engine identities or the order of the input
/// collections.
fn tiebreak(salt: u64, hidden: u64) -> u64 {
    let mut h = Fnv::new();
    h.word(salt);
    h.word(hidden);
    h.finish()
}

/// Builds `team`'s observations for `tick` from `world` and adds them to
/// `picture`. The result does not depend on the order of `world.units`,
/// the field's gates or its obstacles.
#[cfg(test)]
pub(crate) fn sense(world: &World, picture: &mut TeamPicture, tick: u32) {
    sense_with(world, picture, tick, &BTreeSet::new());
}

/// As [`sense`], and also reports which of the units in `wanting` made an
/// ordinary observation of at least one enemy unit this tick, each judged
/// on its own sensors alone (ruleset v10 §9.5 [council]: first contact "by
/// observing unit"). Ordinary sensing stops testing an enemy once any
/// teammate has seen it; a unit in `wanting` keeps testing until it has
/// seen one itself, so the answer does not depend on which teammate was
/// tested first. The picture is the same whatever `wanting` holds.
pub(crate) fn sense_with(
    world: &World,
    picture: &mut TeamPicture,
    tick: u32,
    wanting: &BTreeSet<UnitUid>,
) -> BTreeSet<UnitUid> {
    let mut observers: BTreeSet<UnitUid> = BTreeSet::new();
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
    let mut new_blocks: BTreeMap<u32, BTreeSet<Cell>> = BTreeMap::new();
    let mut new_gates: BTreeSet<TeamId> = BTreeSet::new();
    let mut pads_closed: BTreeSet<(u64, u64)> = BTreeSet::new();
    let mut pads_open: BTreeSet<(u64, u64)> = BTreeSet::new();

    for me in world
        .units
        .iter()
        .filter(|u| u.team == team && u.state.senses())
    {
        let occ = occluders(&[me.uid]);
        let wants = wanting.contains(&me.uid);
        for sensor in &me.sensors {
            let eye = Eye::of(me.pos, me.heading, sensor);
            for other in world.units.iter().filter(|u| u.team != team) {
                let needed =
                    !seen_units.contains(&other.uid) || (wants && !observers.contains(&me.uid));
                if !needed || !eye.covers(other.pos) {
                    continue;
                }
                if eye.clear(other.pos, &occluders(&[me.uid, other.uid])) {
                    seen_units.insert(other.uid);
                    if wants {
                        observers.insert(me.uid);
                    }
                }
            }
            for (&number, blocks) in &world.blocks.by_obstacle {
                for b in blocks {
                    let already = picture.knows_block(number, b.cell)
                        || new_blocks.get(&number).is_some_and(|s| s.contains(&b.cell));
                    if !already && b.pieces.iter().any(|p| eye.sees_piece(p, &occ)) {
                        new_blocks.entry(number).or_default().insert(b.cell);
                    }
                }
            }
            for (gi, g) in world.field.gates.iter().enumerate() {
                let Some(owner) = world.gate_teams.get(gi).copied().flatten() else {
                    continue;
                };
                if owner == team || picture.gates.contains_key(&owner) || new_gates.contains(&owner)
                {
                    continue;
                }
                // From inside the rectangle the observer's own position is
                // sensed (N12).
                if g.area.contains(me.pos)
                    || rect_pieces(&g.area).iter().any(|p| eye.sees_piece(p, &occ))
                {
                    new_gates.insert(owner);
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
                    && (pad.disc.centre.dist(me.pos) <= pad.disc.radius
                        || eye.sees_piece(&circle_piece(pad.disc), &occ))
                {
                    pads_open.insert(key);
                }
            }
        }
    }

    // Team labels (ruleset v8 §6.1 [council]): new enemy teams numbered by
    // their least observed key this tick, (x, y, kind), where a unit's
    // centre comes before a gate's minimum corner at equal coordinates. The
    // key is total over what the team observed, so no tie falls back to the
    // hidden team identity (P2).
    let mut first_seen: BTreeMap<TeamId, SeenKey> = BTreeMap::new();
    let mut note = |t: TeamId, key: SeenKey| {
        first_seen
            .entry(t)
            .and_modify(|q| {
                if key.cmp(q).is_lt() {
                    *q = key;
                }
            })
            .or_insert(key);
    };
    for u in world.units.iter().filter(|u| seen_units.contains(&u.uid)) {
        note(u.team, SeenKey::unit(u));
    }
    for (gi, g) in world.field.gates.iter().enumerate() {
        if let Some(owner) = world.gate_teams.get(gi).copied().flatten() {
            if new_gates.contains(&owner) {
                note(owner, SeenKey::gate(g.area.min));
            }
        }
    }
    let mut fresh_teams: Vec<(TeamId, SeenKey)> = first_seen
        .into_iter()
        .filter(|(t, _)| !picture.labels.contains_key(t))
        .collect();
    // v9 §6.1 [council]: "The same applies to identical first-discovery
    // keys for enemy teams."
    let salt = picture.salt;
    fresh_teams.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(tiebreak(salt, u64::from(a.0 .0)).cmp(&tiebreak(salt, u64::from(b.0 .0))))
    });
    for (t, _) in fresh_teams {
        let label = TeamLabel(u8::try_from(picture.labels.len()).expect("at most five teams"));
        picture.labels.insert(t, label);
    }
    let labels = picture.labels.clone();
    let label_of = |t: TeamId| labels[&t];

    // Contacts: new identities in order of what the team observed, so
    // nothing depends on unit order or engine identity. Ruleset v9 §6.1
    // [council]: "When newly observed units have identical centre
    // coordinates, distinguish them first by their observable state, chassis
    // size and any already established team label. Where otherwise
    // indistinguishable observations still require separate identities, use
    // a reproducible, observing-team-local tie-break independent of
    // collection order."
    let mut fresh: Vec<&SeenUnit> = world
        .units
        .iter()
        .filter(|u| seen_units.contains(&u.uid) && !picture.contacts.contains_key(&u.uid))
        .collect();
    fresh.sort_by(|a, b| {
        SeenKey::unit(a)
            .cmp(&SeenKey::unit(b))
            .then(label_of(a.team).cmp(&label_of(b.team)))
            .then(tiebreak(salt, a.uid.0).cmp(&tiebreak(salt, b.uid.0)))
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
                team: label_of(u.team),
                state: u.state,
                tick,
            },
        );
    }

    record_blocks(picture, world.blocks, new_blocks);

    for (gi, g) in world.field.gates.iter().enumerate() {
        if let Some(owner) = world.gate_teams.get(gi).copied().flatten() {
            if new_gates.contains(&owner) {
                picture.gates.insert(
                    owner,
                    KnownGate {
                        area: g.area,
                        team: label_of(owner),
                        tick,
                    },
                );
            }
        }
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
    observers
}

/// Adds newly discovered blocks to `picture` (ruleset §6.1), giving each
/// newly discovered obstacle a team-local identity ordered by everything the
/// team now sees of it: its newly discovered blocks in cell order, geometry
/// included (N10). Ordinary sensing and the starting survey share this, so
/// both allocate identities from the same store in the same order (ref-8
/// §2.2 [council]).
fn record_blocks(
    picture: &mut TeamPicture,
    blocks: &FieldBlocks,
    new_blocks: BTreeMap<u32, BTreeSet<Cell>>,
) {
    let key_of = |number: u32, cells: &BTreeSet<Cell>| -> Vec<f64> {
        let mut k = Vec::new();
        for &cell in cells {
            k.extend([f64::from(cell.0), f64::from(cell.1)]);
            k.extend(blocks.block(number, cell).shape.numbers());
        }
        k
    };
    let mut fresh_obstacles: Vec<(u32, Vec<f64>)> = new_blocks
        .iter()
        .filter(|(n, _)| !picture.obstacles.contains_key(n))
        .map(|(&n, cells)| (n, key_of(n, cells)))
        .collect();
    fresh_obstacles.sort_by(|a, b| {
        a.1.iter()
            .zip(&b.1)
            .map(|(x, y)| x.total_cmp(y))
            .find(|o| o.is_ne())
            .unwrap_or(a.1.len().cmp(&b.1.len()))
    });
    for (n, _) in fresh_obstacles {
        picture
            .obstacles
            .insert(n, (ObstacleId(picture.next_obstacle), BTreeMap::new()));
        picture.next_obstacle += 1;
    }
    for (number, cells) in new_blocks {
        let entry = &mut picture.obstacles.get_mut(&number).expect("registered").1;
        for cell in cells {
            entry.insert(cell, blocks.block(number, cell).shape.clone());
        }
    }
}

/// The starting survey (ruleset v9 §2, ref-8 §2.2): one observation by a
/// notional sensor at `origin` (the gate area's centre) with a 360° arc and
/// range `range`, made once, before step 1 of tick 0.
///
/// ref-8 §2.2: "The survey discovers static obstacle blocks only, using the
/// ordinary discovery and visibility rules in §4.4. Static obstacles occlude
/// its sight lines. It ignores all units, launch pads and gate markings,
/// both as observations and as occluders." So only the field's obstacles go
/// in, and nothing that depends on the roster or on which gates are held.
/// Its blocks enter the permanent picture through the same identity store
/// as ordinary discovery. Discovered blocks carry no tick in this build, so
/// "observation tick 0" has nothing further to record.
pub(crate) fn survey(
    field: &Field,
    blocks: &FieldBlocks,
    origin: Vec2,
    range: f64,
    picture: &mut TeamPicture,
) {
    let occ: Vec<Occ> = field
        .obstacles
        .iter()
        .map(|o| Occ::Shape(&o.shape))
        .collect();
    let eye = Eye {
        origin,
        direction: 0.0,
        range,
        arc: TAU,
    };
    let mut new_blocks: BTreeMap<u32, BTreeSet<Cell>> = BTreeMap::new();
    for (&number, list) in &blocks.by_obstacle {
        for b in list {
            if !picture.knows_block(number, b.cell)
                && b.pieces.iter().any(|p| eye.sees_piece(p, &occ))
            {
                new_blocks.entry(number).or_default().insert(b.cell);
            }
        }
    }
    record_blocks(picture, blocks, new_blocks);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{ComponentId, ComponentKind, Mount};
    use crate::hash::Fnv;
    use crate::unit::Rules;

    fn sensor(id: ComponentId, mount: Mount) -> FittedSensor {
        let rules = Rules::ref9();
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
            spec: Rules::ref9().catalogue.proximity,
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
            uid: UnitUid(u64::from(uid)),
            team: TeamId(u32::from(team)),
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
        let b: Vec<(i32, i32)> = s.blocks.by_obstacle[&1].iter().map(|b| b.cell).collect();
        let want: Vec<(i32, i32)> = (15..=19)
            .flat_map(|i| (9..=12).map(move |j| (i, j)))
            .collect();
        assert_eq!(b, want);
        // The block at (15, 9) is 620..640 × 380..400.
        match &s.blocks.by_obstacle[&1][0].shape {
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
    /// lend range to proximity (40 m, all round). Each target is tested on
    /// its own, so no target screens another (N13).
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
        let sees = |x: f64| {
            let target = unit(2, 1, x, 860.0, 0.0, vec![]);
            let mut p = TeamPicture::new(TeamId(0));
            s.sense(&[me.clone(), target], &mut p, 3);
            p.contacts().len() == 1
        };
        assert!(!sees(200.0), "100 m behind: S2's range, proximity's arc");
        assert!(sees(265.0), "35 m behind: proximity");
        assert!(sees(500.0), "200 m ahead: S2");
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

    /// A wall of stunned units in front of obstacle 1's west face, with one
    /// 0.2 m gap. Through the gap the observer sees the face's block (15,
    /// 11) and nothing else of the obstacle; close the gap and it sees none
    /// of it (N13). Sampling at any fixed spacing could miss the gap; the
    /// critical-point search cannot.
    #[test]
    fn a_block_seen_through_a_narrow_gap_is_discovered() {
        let s = Scene::crossroads();
        let me = unit(
            1,
            0,
            560.0,
            450.0,
            0.0,
            vec![proximity(), sensor(ComponentId::S1, Mount::Front)],
        );
        let look = |gap_lo: f64, gap_hi: f64| {
            let mut units = vec![me.clone()];
            let ys = [
                gap_lo - 45.0,
                gap_lo - 30.0,
                gap_lo - 15.0,
                gap_lo,
                gap_hi,
                gap_hi + 15.0,
                gap_hi + 30.0,
                gap_hi + 45.0,
            ];
            for (k, y) in ys.into_iter().enumerate() {
                let mut u = unit(10 + k as u32, 1, 600.0, y, 0.0, vec![]);
                u.state = UnitState::Stunned;
                units.push(u);
            }
            let mut p = TeamPicture::new(TeamId(0));
            s.sense(&units, &mut p, 0);
            near_cells(&p)
        };
        // Radius 8 at 441.9 and 458.1 leaves (449.9, 450.1) open.
        let one: BTreeSet<(i32, i32)> = [(15, 11)].into_iter().collect();
        assert_eq!(look(441.9, 458.1), one);
        // 442.4 and 457.6 overlap: closed.
        assert_eq!(look(442.4, 457.6), BTreeSet::new());
    }

    /// A disc of radius 30 at (700, 700) has nine blocks. From (600, 700)
    /// the visible boundary is the arc within acos(0.3) of due west, which
    /// lies in exactly five of them. Each published block lies in its
    /// square, its arc points on the boundary (N13, N4).
    #[test]
    fn a_circle_is_discovered_a_block_at_a_time() {
        let mut s = Scene::crossroads();
        s.field.obstacles = vec![crate::field::Obstacle {
            number: 1,
            shape: Shape::Circle(Circle {
                centre: Vec2::new(700.0, 700.0),
                radius: 30.0,
            }),
        }];
        s.blocks = FieldBlocks::new(&s.field);
        let all: BTreeSet<(i32, i32)> = s.blocks.by_obstacle[&1].iter().map(|b| b.cell).collect();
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
        let want: BTreeSet<(i32, i32)> = [(16, 16), (16, 17), (16, 18), (17, 16), (17, 18)]
            .into_iter()
            .collect();
        assert_eq!(cells(&p), want);
        let centre = Vec2::new(700.0, 700.0);
        for (cell, shape) in &p.obstacles()[0].blocks {
            let r = cell_rect(cell.0, cell.1);
            let BlockShape::Round { arcs, chords } = shape else {
                panic!("{shape:?}");
            };
            assert!(!arcs.is_empty());
            for a in arcs {
                for q in [a.from, a.mid, a.to] {
                    assert!(in_closed_rect(q, &r), "{cell:?} {q:?}");
                    assert!((q.dist(centre) - 30.0).abs() < 1e-9, "{cell:?} {q:?}");
                }
            }
            for &(a, b) in chords {
                assert!(in_closed_rect(a, &r) && in_closed_rect(b, &r));
                assert!(a.dist(centre) <= 30.0 + 1e-9 && b.dist(centre) <= 30.0 + 1e-9);
            }
        }
    }

    /// Enemy gates are discovered; the team's own gate and an unused gate,
    /// each in plain view, are not (N13).
    #[test]
    fn enemy_gates_are_discovered_and_own_and_unused_gates_are_not() {
        let s = Scene::crossroads();
        let look = |x: f64, y: f64, heading: f64| {
            let me = unit(
                1,
                0,
                x,
                y,
                heading,
                vec![sensor(ComponentId::S1, Mount::Front)],
            );
            let mut p = TeamPicture::new(TeamId(0));
            s.sense(&[me], &mut p, 7);
            p.gates()
        };
        assert_eq!(
            look(1100.0, 450.0, 0.0),
            vec![KnownGate {
                area: s.field.gates[1].area,
                team: TeamLabel(1),
                tick: 7
            }]
        );
        // Own gate 1, 90 m west, facing it.
        assert_eq!(look(300.0, 450.0, PI), vec![]);
        // Unused gate 3, 60 m north, facing it.
        assert_eq!(look(740.0, 200.0, PI / 2.0), vec![]);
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
    fn contacts_keep_their_identity_go_stale_and_come_back() {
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
        s.sense(&[me.clone(), a.clone(), b.clone()], &mut p, 2);
        let c = p.contacts();
        assert_eq!((c[0].contact, c[0].tick), (ContactId(0), 2));
        assert_eq!(
            (c[1].contact, c[1].tick, c[1].pos),
            (ContactId(1), 1, Vec2::new(320.0, 860.0))
        );
        // a comes back somewhere else: the same contact, no new identity.
        a.pos = Vec2::new(310.0, 840.0);
        s.sense(&[me, a, b], &mut p, 3);
        let c = p.contacts();
        assert_eq!(c.len(), 2);
        assert_eq!(
            (c[1].contact, c[1].tick, c[1].pos),
            (ContactId(1), 3, Vec2::new(310.0, 840.0))
        );
        assert_eq!(p.next_contact, 2);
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

    fn near_cells(p: &TeamPicture) -> BTreeSet<(i32, i32)> {
        cells(p)
            .into_iter()
            .filter(|&(i, j)| (15..=19).contains(&i) && (9..=12).contains(&j))
            .collect()
    }

    /// N6: from (580, 450.2) a 40 m proximity sensor reaches exactly one
    /// point of obstacle 1's west face, (620, 450.2). It is inclusive.
    #[test]
    fn n6_a_boundary_point_exactly_at_range_is_seen() {
        let s = Scene::crossroads();
        let look = |x: f64| {
            let me = unit(1, 0, x, 450.2, 0.0, vec![proximity()]);
            let mut p = TeamPicture::new(TeamId(0));
            s.sense(&[me], &mut p, 0);
            near_cells(&p)
        };
        let one: BTreeSet<(i32, i32)> = [(15, 11)].into_iter().collect();
        assert_eq!(look(580.0), one);
        assert_eq!(look(580.001), one);
        assert_eq!(look(579.999), BTreeSet::new());
    }

    /// N4: a circular obstacle's block reveals the clipped boundary, not
    /// the parent circle (ref-6 §4.4: "A team may infer the rest of a
    /// circle from an arc; it is not told").
    #[test]
    fn n4_a_circle_block_does_not_publish_its_parent_circle() {
        let mut s = Scene::crossroads();
        s.field.obstacles = vec![crate::field::Obstacle {
            number: 1,
            shape: Shape::Circle(Circle {
                centre: Vec2::new(700.0, 700.0),
                radius: 30.0,
            }),
        }];
        s.blocks = FieldBlocks::new(&s.field);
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
        let published = format!("{:?}", p.obstacles());
        assert!(!published.contains("radius"), "{published}");
        assert!(!published.contains("centre"), "{published}");
    }

    /// N12: a unit standing inside an enemy gate senses it, whatever its
    /// sensors' reach to the gate's boundary.
    #[test]
    fn n12_a_unit_inside_an_enemy_gate_discovers_it() {
        let s = Scene::crossroads();
        let me = unit(1, 0, 1280.0, 450.0, 0.0, vec![proximity()]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me], &mut p, 4);
        assert_eq!(p.gates().len(), 1);
    }

    fn picture_hash(p: &TeamPicture) -> u64 {
        let mut h = Fnv::new();
        p.hash_into(&mut h);
        h.finish()
    }

    /// N8: the picture hash sees one revealed vertex, a gate's far corner
    /// and an identity association that the public view cannot show.
    #[test]
    fn n8_the_picture_hash_sees_geometry_extents_and_associations() {
        let s = Scene::crossroads();
        let me = unit(
            1,
            0,
            1100.0,
            450.0,
            0.0,
            vec![proximity(), sensor(ComponentId::S1, Mount::Front)],
        );
        let e1 = unit(2, 1, 1125.0, 430.0, 0.0, vec![]);
        let e2 = unit(3, 1, 1125.0, 470.0, 0.0, vec![]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me, e1, e2], &mut p, 0);
        assert_eq!((p.contacts().len(), p.gates().len()), (2, 1));
        assert!(!p.obstacles().is_empty());
        let base = picture_hash(&p);

        let mut q = p.clone();
        let blocks = &mut q.obstacles.values_mut().next().unwrap().1;
        match blocks.values_mut().next().unwrap() {
            BlockShape::Polygon(vs) => vs[0].x += 1e-6,
            BlockShape::Round { arcs, .. } => arcs[0].mid.x += 1e-6,
        }
        assert_ne!(picture_hash(&q), base, "a vertex");

        let mut q = p.clone();
        q.gates.values_mut().next().unwrap().area.max.x += 1.0;
        assert_ne!(picture_hash(&q), base, "a gate's far corner");

        // Swap which engine unit each contact record belongs to: every
        // public record is unchanged, but next tick's updates would go to
        // the other contact.
        let mut q = p.clone();
        let keys: Vec<UnitUid> = q.contacts.keys().copied().collect();
        let (a, b) = (q.contacts[&keys[0]], q.contacts[&keys[1]]);
        q.contacts.insert(keys[0], b);
        q.contacts.insert(keys[1], a);
        assert_eq!(q.view(), p.view());
        assert_ne!(picture_hash(&q), base, "an identity association");
    }

    /// N5, N10: reversing the field's gate array or its obstacle array
    /// changes nothing in a picture, identity maps included.
    #[test]
    fn gate_and_obstacle_order_do_not_change_the_picture() {
        let units = vec![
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
                900.0,
                650.0,
                -0.3,
                vec![proximity(), sensor(ComponentId::S3, Mount::Front)],
            ),
            unit(4, 1, 590.0, 470.0, PI, vec![proximity()]),
            unit(5, 1, 1050.0, 450.0, PI, vec![proximity()]),
        ];
        let run = |s: &Scene| {
            let mut p = TeamPicture::new(TeamId(0));
            for tick in 0..3 {
                s.sense(&units, &mut p, tick);
            }
            p
        };
        let plain = Scene::crossroads();
        let first = run(&plain);
        assert!(first.obstacles().len() >= 3);
        assert_eq!(first.gates().len(), 1);
        let mut gates = Scene::crossroads();
        gates.field.gates.reverse();
        gates.gate_teams.reverse();
        assert_eq!(run(&gates), first);
        let mut obstacles = Scene::crossroads();
        obstacles.field.obstacles.reverse();
        obstacles.blocks = FieldBlocks::new(&obstacles.field);
        assert_eq!(run(&obstacles), first);
    }

    /// P2 (cp4): two enemy teams first seen on the same tick at the same
    /// coordinates, one as a unit centre and the other as its gate's minimum
    /// corner. The unit comes first whatever the hidden team numbers are.
    #[test]
    fn p2_an_exact_discovery_tie_does_not_reveal_hidden_team_order() {
        let look = |unit_team: u8, gate_team: u32| {
            let mut s = Scene::crossroads();
            s.gate_teams = vec![Some(TeamId(0)), Some(TeamId(gate_team)), None];
            let me = unit(1, 0, 1151.0, 390.0, 0.0, vec![proximity()]);
            let mut xs = unit(2, unit_team, 1190.0, 390.0, 0.0, vec![]);
            xs.radius = 5.0;
            xs.size = SizeClass::XS;
            let mut p = TeamPicture::new(TeamId(0));
            s.sense(&[me, xs], &mut p, 4);
            let v = p.view();
            assert_eq!((v.contacts.len(), v.gates.len()), (1, 1), "{v:?}");
            v
        };
        let a = look(5, 7);
        let b = look(7, 5);
        assert_eq!(a, b);
        assert_eq!(a.contacts[0].team, TeamLabel(1));
        assert_eq!(a.gates[0].team, TeamLabel(2));
    }

    /// P4 (cp4): a circle wholly inside one discovery square is published
    /// as two semicircular arcs, so every arc has three distinct points.
    #[test]
    fn p4_a_whole_circle_is_published_as_two_semicircles() {
        let mut s = Scene::crossroads();
        s.field.obstacles = vec![crate::field::Obstacle {
            number: 1,
            shape: Shape::Circle(Circle {
                centre: Vec2::new(100.0, 100.0),
                radius: 10.0,
            }),
        }];
        s.blocks = FieldBlocks::new(&s.field);
        let me = unit(1, 0, 100.0, 125.0, 0.0, vec![proximity()]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me], &mut p, 0);
        let o = p.obstacles();
        assert_eq!(o.len(), 1);
        let (cell, shape) = &o[0].blocks[0];
        assert_eq!(*cell, (2, 2));
        let BlockShape::Round { arcs, chords } = shape else {
            panic!("{shape:?}");
        };
        assert!(chords.is_empty());
        assert_eq!(arcs.len(), 2, "{arcs:?}");
        for a in arcs {
            assert!(a.from.dist(a.to) > 19.999, "{a:?}");
            assert!(a.from.dist(a.mid) > 1.0 && a.to.dist(a.mid) > 1.0, "{a:?}");
        }
    }

    // ------------------------------------------------- sprint 002, WI 5548

    fn survey_cells(field: &Field, origin: Vec2, range: f64) -> TeamPicture {
        let blocks = FieldBlocks::new(field);
        let mut p = TeamPicture::new(TeamId(0));
        survey(field, &blocks, origin, range, &mut p);
        p
    }

    fn cells_by_number(p: &TeamPicture) -> BTreeMap<u32, BTreeSet<Cell>> {
        p.obstacles
            .iter()
            .map(|(&n, (_, b))| (n, b.keys().copied().collect()))
            .collect()
    }

    /// ref-8 §2.2: "On Crossroads at 200 m: gates 1 and 2 each learn three
    /// blocks of the nearer round obstacle (its nearest surface is 163.49 m
    /// away), and gate 3 learns five blocks of the wall 100 m in front of
    /// it, the fifth by tangential sight along the wall's east edge. These
    /// are test values." The cells are Astra's
    /// (`reviews/ken-rulings-astra.md`, "Crossroads survey calculation").
    #[test]
    fn the_crossroads_starting_survey_is_exactly_the_documented_blocks() {
        let f = Field::crossroads();
        let want: [(Vec2, u32, &[Cell]); 3] = [
            (Vec2::new(120.0, 450.0), 8, &[(5, 7), (5, 8), (6, 8)]),
            (Vec2::new(1280.0, 450.0), 9, &[(28, 14), (29, 14), (29, 15)]),
            (
                Vec2::new(700.0, 80.0),
                4,
                &[(14, 4), (15, 4), (16, 4), (17, 4), (17, 5)],
            ),
        ];
        for (gi, (centre, number, cells)) in want.into_iter().enumerate() {
            assert_eq!(f.gates[gi].centre(), centre);
            let p = survey_cells(&f, centre, 200.0);
            let mut expect = BTreeMap::new();
            expect.insert(number, cells.iter().copied().collect::<BTreeSet<Cell>>());
            assert_eq!(cells_by_number(&p), expect, "gate {}", gi + 1);
            // One obstacle, one team-local identity; no contacts, gates,
            // pads or team labels.
            let v = p.view();
            assert_eq!(v.obstacles.len(), 1);
            assert_eq!(v.obstacles[0].id, ObstacleId(0));
            assert!(v.contacts.is_empty() && v.gates.is_empty() && v.pads.is_empty());
            assert_eq!(v.teams_seen, 0);
        }
    }

    /// ref-8 §2.2: the survey "ignores all units, launch pads and gate
    /// markings, both as observations and as occluders" ([agreed] for the
    /// team's own pads and waiting units). On Crossroads gate 1's own closed
    /// pads stand between its centre and circle 8: the same sensor with the
    /// 24 closed pads as occluders would see less. The survey sees all
    /// three blocks.
    #[test]
    fn a_closed_friendly_pad_does_not_hide_anything_from_the_survey() {
        let f = Field::crossroads();
        let blocks = FieldBlocks::new(&f);
        let centre = f.gates[0].centre();
        let eye = Eye {
            origin: centre,
            direction: 0.0,
            range: 200.0,
            arc: TAU,
        };
        let mut occ: Vec<Occ> = f.obstacles.iter().map(|o| Occ::Shape(&o.shape)).collect();
        occ.extend(f.gates[0].pads.iter().map(|&c| {
            Occ::Disc(Circle {
                centre: c,
                radius: 12.0,
            })
        }));
        let with_pads: BTreeSet<Cell> = blocks.by_obstacle[&8]
            .iter()
            .filter(|b| b.pieces.iter().any(|p| eye.sees_piece(p, &occ)))
            .map(|b| b.cell)
            .collect();
        let surveyed = &cells_by_number(&survey_cells(&f, centre, 200.0))[&8];
        assert!(
            with_pads.len() < surveyed.len(),
            "pads would hide {with_pads:?} of {surveyed:?}"
        );
        assert_eq!(surveyed.len(), 3);
    }

    /// ref-8 §2.2: "The result does not depend on the roster, on the other
    /// teams' gate assignments or on the order of the field's arrays." The
    /// survey takes no roster and no assignment; here the obstacle array is
    /// reversed and the picture, identities included, is unchanged.
    #[test]
    fn the_survey_does_not_depend_on_the_obstacle_array_order() {
        let f = Field::crossroads();
        let mut g = Field::crossroads();
        g.obstacles.reverse();
        g.gates.reverse();
        for gi in 0..3 {
            let c = f.gates[gi].centre();
            let a = survey_cells(&f, c, 200.0);
            let b = survey_cells(&g, c, 200.0);
            assert_eq!(picture_hash(&a), picture_hash(&b));
            assert_eq!(a.view(), b.view());
        }
        // A wider survey from the field's middle discovers several
        // obstacles; their identities do not follow the array either.
        let mid = Vec2::new(700.0, 640.0);
        let a = survey_cells(&f, mid, 400.0);
        let b = survey_cells(&g, mid, 400.0);
        assert!(a.view().obstacles.len() > 3);
        assert_eq!(a.view(), b.view());
    }

    /// ref-8 §2.2 [council]: "The survey may discover no obstacle blocks."
    /// and "The simulator never manufactures a discovery or enlarges the
    /// radius to fill a picture." Inclusive range: a boundary point exactly
    /// at the radius is discovered, one just beyond is not.
    #[test]
    fn a_survey_can_discover_nothing_and_its_range_is_inclusive() {
        let f = Field::crossroads();
        // Circle 8 is 163.49 m from gate 1's centre at its nearest.
        let centre = f.gates[0].centre();
        let near = Vec2::new(250.0, 300.0).dist(centre) - 35.0;
        assert!(survey_cells(&f, centre, near - 1e-6).obstacles.is_empty());
        assert_eq!(
            cells_by_number(&survey_cells(&f, centre, near))[&8].len(),
            1,
            "the nearest point alone, at exactly the range"
        );
        assert!(survey_cells(&f, centre, 100.0).view().obstacles.is_empty());
    }

    /// ref-8 §2.2 [council]: "Later observations of the same obstacle
    /// retain its identity and add newly discovered blocks without
    /// duplicating existing ones." Gate 3's wall, then a unit north-west of
    /// it sees its west end.
    #[test]
    fn later_sensing_extends_a_surveyed_obstacle_under_the_same_identity() {
        let s = Scene::crossroads();
        let mut p = TeamPicture::new(TeamId(0));
        survey(&s.field, &s.blocks, Vec2::new(700.0, 80.0), 200.0, &mut p);
        let before = cells_by_number(&p)[&4].clone();
        assert_eq!(before.len(), 5);
        let me = unit(1, 0, 540.0, 195.0, 0.0, vec![proximity()]);
        s.sense(&[me], &mut p, 70);
        let after = cells_by_number(&p)[&4].clone();
        assert!(after.is_superset(&before) && after.len() > before.len());
        assert_eq!(p.obstacles.len(), 1);
        assert_eq!(p.obstacles[&4].0, ObstacleId(0));
        assert_eq!(p.next_obstacle, 1);
        let v = p.view();
        assert_eq!(v.obstacles[0].blocks.len(), after.len());
    }

    /// Ruleset v9 §6.1 [Ken]: "An enemy unit keeps one contact identity in
    /// a team's picture for the whole segment. Any unit of the team that
    /// observes it, at any time, updates that same contact, whether or not
    /// contact was lost in between." Unit A sees the enemy; it goes out of
    /// every sensor's reach for some ticks; unit B, elsewhere, sees it and
    /// updates A's contact; then A and B both see it at once.
    #[test]
    fn a_contact_keeps_its_identity_across_lost_contact_and_observers() {
        let s = Scene::crossroads();
        let a = unit(1, 0, 300.0, 860.0, 0.0, vec![proximity()]);
        let b = unit(2, 0, 500.0, 860.0, 0.0, vec![proximity()]);
        let decoy = unit(9, 1, 290.0, 880.0, 0.0, vec![]);
        let mut enemy = unit(3, 1, 320.0, 860.0, 0.0, vec![]);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(
            &[a.clone(), b.clone(), enemy.clone(), decoy.clone()],
            &mut p,
            1,
        );
        let id = p.contacts[&enemy.uid].contact;
        // Lost: between the two, out of both proximity ranges.
        enemy.pos = Vec2::new(400.0, 860.0);
        for t in 2..5 {
            s.sense(
                &[a.clone(), b.clone(), enemy.clone(), decoy.clone()],
                &mut p,
                t,
            );
        }
        assert_eq!(p.contacts[&enemy.uid].tick, 1);
        // Seen again, by the other unit only.
        enemy.pos = Vec2::new(480.0, 860.0);
        s.sense(
            &[a.clone(), b.clone(), enemy.clone(), decoy.clone()],
            &mut p,
            5,
        );
        let o = p.contacts[&enemy.uid];
        assert_eq!((o.contact, o.tick, o.pos), (id, 5, enemy.pos));
        // Seen by both at once: still one contact.
        let b2 = unit(2, 0, 340.0, 880.0, 0.0, vec![proximity()]);
        enemy.pos = Vec2::new(320.0, 870.0);
        s.sense(&[a, b2, enemy.clone(), decoy], &mut p, 6);
        assert_eq!(p.contacts[&enemy.uid].contact, id);
        assert_eq!(p.contacts.len(), 2);
        assert_eq!(p.next_contact, 2);
    }

    /// R8 and ruleset v9 §6.1 [council]: two units disabled at the same
    /// point on different ticks are discovered together by a third team.
    /// Their identities are distinguished by observable state, then size,
    /// then team label, then the observer's own salted tie-break, never by
    /// the order the engine holds them in.
    #[test]
    fn coincident_markers_are_numbered_without_engine_order() {
        let s = Scene::crossroads();
        let me = unit(1, 0, 300.0, 860.0, 0.0, vec![proximity()]);
        let at = |uid: u32, team: u8, size: SizeClass| {
            let mut u = unit(uid, team, 320.0, 860.0, 0.0, vec![]);
            u.state = UnitState::Disabled;
            u.size = size;
            u
        };
        let ids = |units: Vec<SeenUnit>, salt: u64| -> BTreeMap<UnitUid, ContactId> {
            let mut p = TeamPicture::salted(TeamId(0), salt);
            let mut all = vec![me.clone()];
            all.extend(units);
            s.sense(&all, &mut p, 1);
            p.contacts.iter().map(|(u, o)| (*u, o.contact)).collect()
        };
        // Different sizes: the smaller size class first, either order.
        let x = at(11, 1, SizeClass::L);
        let y = at(12, 1, SizeClass::S);
        for units in [vec![x.clone(), y.clone()], vec![y.clone(), x.clone()]] {
            let got = ids(units, 5);
            assert!(got[&y.uid] < got[&x.uid], "{got:?}");
        }
        // Same size, different known teams: the lower team label first.
        let mut p = TeamPicture::new(TeamId(0));
        p.labels.insert(TeamId(2), TeamLabel(1));
        p.labels.insert(TeamId(1), TeamLabel(2));
        let u = at(21, 1, SizeClass::M);
        let w = at(22, 2, SizeClass::M);
        s.sense(&[me.clone(), u.clone(), w.clone()], &mut p, 1);
        assert!(p.contacts[&w.uid].contact < p.contacts[&u.uid].contact);
        // Indistinguishable: the salted tie-break decides, the same for
        // every listing order, and it is not engine order for every salt.
        let a = at(31, 1, SizeClass::M);
        let b = at(32, 1, SizeClass::M);
        let mut orders = BTreeSet::new();
        for salt in 0..16u64 {
            let one = ids(vec![a.clone(), b.clone()], salt);
            let two = ids(vec![b.clone(), a.clone()], salt);
            assert_eq!(one, two, "salt {salt}");
            orders.insert(one[&a.uid] < one[&b.uid]);
        }
        assert_eq!(orders.len(), 2, "the order follows the salt, not the uid");
    }

    /// R8, for team labels: two enemy teams whose markers coincide are
    /// first seen on the same tick. Labels are given by observable state
    /// and size, then the salted tie-break, never by hidden team number.
    #[test]
    fn coincident_markers_of_new_teams_get_labels_without_hidden_order() {
        let s = Scene::crossroads();
        let me = unit(1, 0, 300.0, 860.0, 0.0, vec![proximity()]);
        let marker = |uid: u32, team: u8, state: UnitState| {
            let mut u = unit(uid, team, 320.0, 860.0, 0.0, vec![]);
            u.state = state;
            u
        };
        // A protected unit (state code 1) before a disabled one (3). (A
        // stunned unit would hide a marker under it: its footprint blocks
        // the sight line to the marker's centre.)
        let st = marker(41, 2, UnitState::Active { protected: true });
        let di = marker(42, 1, UnitState::Disabled);
        let mut p = TeamPicture::new(TeamId(0));
        s.sense(&[me.clone(), di.clone(), st.clone()], &mut p, 1);
        assert_eq!(p.contacts[&st.uid].team, TeamLabel(1));
        assert_eq!(p.contacts[&di.uid].team, TeamLabel(2));
        // Both disabled: the salt decides, independent of listing order.
        let mut outcomes = BTreeSet::new();
        for salt in 0..16u64 {
            let one_of = |units: Vec<SeenUnit>| {
                let mut p = TeamPicture::salted(TeamId(0), salt);
                s.sense(&units, &mut p, 1);
                p.labels[&TeamId(1)]
            };
            let x = marker(51, 1, UnitState::Disabled);
            let y = marker(52, 2, UnitState::Disabled);
            let first = one_of(vec![me.clone(), x.clone(), y.clone()]);
            assert_eq!(first, one_of(vec![me.clone(), y, x]), "salt {salt}");
            outcomes.insert(first);
        }
        assert_eq!(outcomes.len(), 2);
    }
}
