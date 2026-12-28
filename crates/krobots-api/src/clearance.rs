//! The block-clearance helper (scout controller specification `scout-1`
//! §4.1, [council]): the distance from a point or a segment to one
//! discovered obstacle block, from what the team picture publishes and
//! nothing else.
//!
//! Any team may use it; the XS spec scout's fixed controller plans with it.
//! The specification defines a block's region:
//!
//! - "A polygon block's region is the convex hull of its listed vertices.
//!   Repeated and collinear vertices are accepted."
//! - "A round block's region is the intersection of its reconstructed disc
//!   with its closed 40 m discovery square (the square named by the
//!   block's cell)." The disc is reconstructed from the published arc with
//!   the longest chord ([`reconstruct`]); if no arc reconstructs, the region
//!   is "the convex hull of all published arc points and chord ends".
//! - "The distance to a region is zero for a point inside it or a segment
//!   that meets it, and otherwise the least Euclidean distance between the
//!   two."
//!
//! The picture does not carry an obstacle's parent circle (ref-11 §4.4),
//! so two blocks of one round obstacle are two regions, each planned
//! around independently, and nothing outside a block's square is part of
//! it. Distances are exact up to floating-point rounding; the scout's
//! `1e-9 m` clearance tolerance is the caller's (§2), not the helper's.

use crate::geom::{point_segment_dist, segment_segment_dist, Circle, Rect, Vec2};
use crate::maths;
use crate::sensing::{cell_square, ArcPiece, BlockShape, Cell};

/// The region one discovered block occupies (§4.1).
#[derive(Clone, Debug, PartialEq)]
pub enum BlockRegion {
    /// The convex hull of a set of points, as its vertices without repeats
    /// or collinear points, anticlockwise in (x, y) as stored: one point,
    /// the two ends of a segment, or a convex polygon of three or more.
    Hull(Vec<Vec2>),
    /// A reconstructed disc clipped to its closed discovery square.
    Disc {
        /// The reconstructed circle.
        circle: Circle,
        /// The block's closed 40 m square.
        square: Rect,
    },
}

/// The circle through one published arc's three samples, or `None` when
/// the specification rejects the arc for reconstruction (§4.1): "Reject the
/// arc for reconstruction if its three points are not distinct or
/// `abs(z) ≤ 1e−9 × L` [...] Reject a non-finite centre or a non-finite or
/// non-positive radius."
///
/// With `u = from − mid`, `v = to − mid`, `L = from.dist(to)`,
/// `z = u.cross(v)`, `U = u.dot(u)` and `V = v.dot(v)`, the centre is
/// `mid + ((U × v.y − V × u.y) / (2 × z), (V × u.x − U × v.x) / (2 × z))`
/// and the radius its distance to `mid`, evaluated in that order.
pub fn reconstruct(arc: &ArcPiece) -> Option<Circle> {
    let ArcPiece { from, mid, to } = *arc;
    if from == mid || mid == to || from == to {
        return None;
    }
    let u = from - mid;
    let v = to - mid;
    let l = from.dist(to);
    let z = u.cross(v);
    if z.abs() <= 1e-9 * l {
        return None;
    }
    let big_u = u.dot(u);
    let big_v = v.dot(v);
    let centre = mid
        + Vec2::new(
            (big_u * v.y - big_v * u.y) / (2.0 * z),
            (big_v * u.x - big_u * v.x) / (2.0 * z),
        );
    if !(centre.x.is_finite() && centre.y.is_finite()) {
        return None;
    }
    let radius = centre.dist(mid);
    (radius.is_finite() && radius > 0.0).then_some(Circle { centre, radius })
}

impl BlockRegion {
    /// The region of the block `shape` published for `cell` (§4.1).
    pub fn of(cell: Cell, shape: &BlockShape) -> Self {
        match shape {
            BlockShape::Polygon(vertices) => BlockRegion::Hull(convex_hull(vertices)),
            BlockShape::Round { arcs, chords } => {
                // "Use the remaining arc with greatest L, the first in the
                // published list on a tie."
                let mut best: Option<(f64, Circle)> = None;
                for arc in arcs {
                    if let Some(circle) = reconstruct(arc) {
                        let l = arc.from.dist(arc.to);
                        if best.is_none_or(|(b, _)| l > b) {
                            best = Some((l, circle));
                        }
                    }
                }
                match best {
                    Some((_, circle)) => BlockRegion::Disc {
                        circle,
                        square: cell_square(cell),
                    },
                    // "If none remains, use the convex hull of all
                    // published arc points and chord ends."
                    None => {
                        let points: Vec<Vec2> = arcs
                            .iter()
                            .flat_map(|a| [a.from, a.mid, a.to])
                            .chain(chords.iter().flat_map(|&(a, b)| [a, b]))
                            .collect();
                        BlockRegion::Hull(convex_hull(&points))
                    }
                }
            }
        }
    }

    /// The distance from `p` to the region: zero inside it.
    pub fn dist_to_point(&self, p: Vec2) -> f64 {
        match self {
            BlockRegion::Hull(h) => match h.len() {
                0 => f64::INFINITY,
                1 => p.dist(h[0]),
                2 => point_segment_dist(p, h[0], h[1]),
                _ => {
                    if hull_contains(h, p) {
                        0.0
                    } else {
                        hull_edges(h)
                            .map(|(a, b)| canonical(a, b))
                            .map(|(a, b)| point_segment_dist(p, a, b))
                            .fold(f64::INFINITY, maths::min)
                    }
                }
            },
            BlockRegion::Disc { circle, square } => {
                if square.contains(p) && p.dist(circle.centre) <= circle.radius {
                    return 0.0;
                }
                let mut best = chords(circle, square)
                    .map(|(a, b)| point_segment_dist(p, a, b))
                    .fold(f64::INFINITY, maths::min);
                if let Some(q) = radial(circle, p) {
                    if square.contains(q) {
                        best = maths::min(best, p.dist(q));
                    }
                }
                best
            }
        }
    }

    /// The distance from the closed segment `ab` to the region: zero if
    /// they meet. The segment is undirected; its ends are taken in
    /// increasing `(x, y)` order (§2), so the result does not depend on
    /// which end is given first.
    pub fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        let (a, b) = canonical(a, b);
        match self {
            BlockRegion::Hull(h) => match h.len() {
                0 => f64::INFINITY,
                1 => point_segment_dist(h[0], a, b),
                2 => segment_segment_dist(a, b, h[0], h[1]),
                _ => {
                    if hull_contains(h, a) || hull_contains(h, b) {
                        0.0
                    } else {
                        hull_edges(h)
                            .map(|(c, d)| canonical(c, d))
                            .map(|(c, d)| segment_segment_dist(a, b, c, d))
                            .fold(f64::INFINITY, maths::min)
                    }
                }
            },
            BlockRegion::Disc { circle, square } => {
                if let Some((c, d)) = clip_to_rect(a, b, square) {
                    if point_segment_dist(circle.centre, c, d) <= circle.radius {
                        return 0.0;
                    }
                }
                // Disjoint: the least distance is to the region's boundary,
                // its chords along the square and its arcs of circle. For
                // an arc, the closest pair is an arc end (a chord end), the
                // radial projection of a segment end, or the circle point
                // whose normal is perpendicular to the segment.
                let mut best = chords(circle, square)
                    .map(|(c, d)| segment_segment_dist(a, b, c, d))
                    .fold(f64::INFINITY, maths::min);
                let mut consider = |q: Vec2| {
                    if square.contains(q) {
                        best = maths::min(best, point_segment_dist(q, a, b));
                    }
                };
                for e in [a, b] {
                    if let Some(q) = radial(circle, e) {
                        consider(q);
                    }
                }
                let d = b - a;
                let len = d.len();
                if len > 0.0 {
                    let n = Vec2::new(-d.y / len, d.x / len);
                    consider(circle.centre + n * circle.radius);
                    consider(circle.centre - n * circle.radius);
                }
                best
            }
        }
    }
}

/// The distance from `p` to the block `shape` published for `cell`.
pub fn block_dist_to_point(cell: Cell, shape: &BlockShape, p: Vec2) -> f64 {
    BlockRegion::of(cell, shape).dist_to_point(p)
}

/// The distance from the segment `ab` to the block `shape` published for
/// `cell`.
pub fn block_dist_to_segment(cell: Cell, shape: &BlockShape, a: Vec2, b: Vec2) -> f64 {
    BlockRegion::of(cell, shape).dist_to_segment(a, b)
}

/// A segment's ends in increasing `(x, y)` order (§2: "Evaluate an
/// undirected segment's distance with endpoints in increasing `(x, y)`
/// order"), so a distance never depends on which end came first: not the
/// query's, and not a hull edge's winding.
fn canonical(a: Vec2, b: Vec2) -> (Vec2, Vec2) {
    if (a.x, a.y) <= (b.x, b.y) {
        (a, b)
    } else {
        (b, a)
    }
}

/// The point of the circle nearest `p`, if `p` is not its centre.
fn radial(circle: &Circle, p: Vec2) -> Option<Vec2> {
    let d = p - circle.centre;
    let len = d.len();
    (len > 0.0).then(|| circle.centre + d * (circle.radius / len))
}

/// The parts of the square's four edges inside the closed disc, a single
/// point of tangency included.
fn chords<'a>(circle: &'a Circle, square: &'a Rect) -> impl Iterator<Item = (Vec2, Vec2)> + 'a {
    let [p0, p1, p2, p3] = [
        square.min,
        Vec2::new(square.max.x, square.min.y),
        square.max,
        Vec2::new(square.min.x, square.max.y),
    ];
    [(p0, p1), (p1, p2), (p3, p2), (p0, p3)]
        .into_iter()
        .filter_map(move |(a, b)| chord_in_disc(a, b, circle))
}

fn chord_in_disc(a: Vec2, b: Vec2, c: &Circle) -> Option<(Vec2, Vec2)> {
    let d = b - a;
    let dd = d.dot(d);
    if dd == 0.0 {
        return (a.dist(c.centre) <= c.radius).then_some((a, a));
    }
    let s0 = (c.centre - a).dot(d) / dd;
    let h = (c.centre - (a + d * s0)).len();
    if h > c.radius {
        return None;
    }
    let half = maths::max(c.radius * c.radius - h * h, 0.0).sqrt() / dd.sqrt();
    let (lo, hi) = (maths::max(s0 - half, 0.0), maths::min(s0 + half, 1.0));
    (lo <= hi).then(|| (a + d * lo, a + d * hi))
}

/// The part of the closed segment `ab` inside the closed rectangle, if any
/// (Liang–Barsky).
fn clip_to_rect(a: Vec2, b: Vec2, r: &Rect) -> Option<(Vec2, Vec2)> {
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
                lo = maths::max(lo, t);
            } else {
                hi = maths::min(hi, t);
            }
        }
    }
    (lo <= hi).then(|| (a + d * lo, a + d * hi))
}

/// The convex hull (Andrew's monotone chain), anticlockwise in stored
/// (x, y), with repeated and collinear points dropped.
fn convex_hull(points: &[Vec2]) -> Vec<Vec2> {
    // Zeros made positive first: `total_cmp` orders −0 before +0, which
    // would split equal points and could drop a hull vertex (A4).
    let mut pts: Vec<Vec2> = points
        .iter()
        .map(|p| Vec2::new(p.x + 0.0, p.y + 0.0))
        .collect();
    pts.sort_by(|p, q| p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y)));
    pts.dedup();
    if pts.len() <= 2 {
        return pts;
    }
    let turn = |o: Vec2, a: Vec2, b: Vec2| (a - o).cross(b - o);
    let mut lower: Vec<Vec2> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && turn(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<Vec2> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && turn(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

fn hull_edges(h: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..h.len()).map(move |i| (h[i], h[(i + 1) % h.len()]))
}

/// Whether `p` is inside or on a hull of three or more vertices.
fn hull_contains(h: &[Vec2], p: Vec2) -> bool {
    hull_edges(h).all(|(a, b)| (b - a).cross(p - a) >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn on(c: Circle, phi: f64) -> Vec2 {
        c.centre + Vec2::new(maths::cos(phi), maths::sin(phi)) * c.radius
    }

    fn arc(c: Circle, from: f64, span: f64) -> ArcPiece {
        ArcPiece {
            from: on(c, from),
            mid: on(c, from + span / 2.0),
            to: on(c, from + span),
        }
    }

    /// Brute force: the distance from `p` to disc ∩ square, sampled.
    fn sampled(circle: Circle, square: Rect, p: Vec2) -> f64 {
        let n = 400;
        let mut best = f64::INFINITY;
        for i in 0..=n {
            for j in 0..=n {
                let q = Vec2::new(
                    square.min.x + square.width() * f64::from(i) / f64::from(n),
                    square.min.y + square.height() * f64::from(j) / f64::from(n),
                );
                if q.dist(circle.centre) <= circle.radius {
                    best = maths::min(best, p.dist(q));
                }
            }
        }
        best
    }

    #[test]
    fn a_short_arc_reconstructs_its_circle() {
        let c = Circle {
            centre: Vec2::new(53.0, 71.0),
            radius: 25.0,
        };
        let got = reconstruct(&arc(c, 0.3, 0.2)).expect("reconstructs");
        assert!(got.centre.dist(c.centre) < 1e-9 && (got.radius - c.radius).abs() < 1e-9);
    }

    #[test]
    fn degenerate_arcs_are_rejected() {
        let p = Vec2::new(10.0, 10.0);
        // An isolated tangency: three identical points.
        assert_eq!(
            reconstruct(&ArcPiece {
                from: p,
                mid: p,
                to: p
            }),
            None
        );
        // Two coinciding samples of a positive-length arc.
        let q = Vec2::new(12.0, 10.0);
        assert_eq!(
            reconstruct(&ArcPiece {
                from: p,
                mid: p,
                to: q
            }),
            None
        );
        // Collinear, and finite but numerically degenerate (|z| ≤ 1e−9 L).
        let flat = ArcPiece {
            from: Vec2::new(0.0, 0.0),
            mid: Vec2::new(1.0, 1e-12),
            to: Vec2::new(2.0, 0.0),
        };
        assert_eq!(reconstruct(&flat), None);
    }

    /// An arc of a circle wholly inside its square: the region is the whole
    /// disc, and the helper agrees with sampling.
    #[test]
    fn a_wholly_enclosed_circle_is_its_disc() {
        let c = Circle {
            centre: Vec2::new(60.0, 60.0),
            radius: 10.0,
        };
        let shape = BlockShape::Round {
            arcs: vec![arc(c, 0.0, PI), arc(c, PI, PI)],
            chords: vec![],
        };
        let r = BlockRegion::of((1, 1), &shape);
        let BlockRegion::Disc { circle, .. } = r else {
            panic!("a disc")
        };
        assert!((circle.radius - 10.0).abs() < 1e-9);
        assert_eq!(r.dist_to_point(Vec2::new(60.0, 60.0)), 0.0);
        assert!((r.dist_to_point(Vec2::new(60.0, 75.0)) - 5.0).abs() < 1e-9);
        // A segment passing 3 m from the disc.
        assert!(
            (r.dist_to_segment(Vec2::new(40.0, 47.0), Vec2::new(80.0, 47.0)) - 3.0).abs() < 1e-9
        );
        // And one through it.
        assert_eq!(
            r.dist_to_segment(Vec2::new(40.0, 60.0), Vec2::new(80.0, 60.0)),
            0.0
        );
    }

    /// A circle internally tangent to a square side, published as two
    /// semicircles (§4.1, the observation representation).
    #[test]
    fn an_internally_tangent_whole_circle_is_its_disc() {
        let c = Circle {
            centre: Vec2::new(50.0, 60.0),
            radius: 10.0,
        };
        let shape = BlockShape::Round {
            arcs: vec![arc(c, PI, PI), arc(c, 0.0, PI)],
            chords: vec![],
        };
        let r = BlockRegion::of((1, 1), &shape);
        assert_eq!(r.dist_to_point(Vec2::new(40.0, 60.0)), 0.0);
        assert!((r.dist_to_point(Vec2::new(37.0, 60.0)) - 3.0).abs() < 1e-9);
    }

    /// A large circle cut by its square: several arcs and chords; the
    /// helper's distances match a sampled region from points all round.
    #[test]
    fn a_clipped_circle_matches_sampling() {
        let c = Circle {
            centre: Vec2::new(45.0, 35.0),
            radius: 22.0,
        };
        let square = cell_square((1, 0));
        // Its published arcs: the parts of the circle in the square.
        let shape = BlockShape::Round {
            arcs: vec![arc(c, -0.6, 1.2)],
            chords: vec![(Vec2::new(40.0, 13.6), Vec2::new(40.0, 56.4))],
        };
        let r = BlockRegion::of((1, 0), &shape);
        assert!(matches!(r, BlockRegion::Disc { .. }));
        for (x, y) in [
            (30.0, 35.0),
            (75.0, 35.0),
            (50.0, 5.0),
            (50.0, -10.0),
            (85.0, 60.0),
            (39.0, 70.0),
            (60.0, 30.0),
        ] {
            let p = Vec2::new(x, y);
            let exact = r.dist_to_point(p);
            let brute = sampled(c, square, p);
            assert!(
                (exact - brute).abs() < 0.15 && exact <= brute + 1e-9,
                "{p:?}: {exact} vs {brute}"
            );
        }
        // A segment beside the square, off the disc: the nearest point is a
        // chord end on the square's left edge.
        let d = r.dist_to_segment(Vec2::new(30.0, 0.0), Vec2::new(30.0, 10.0));
        let end = Vec2::new(40.0, c.centre.y - (22.0f64 * 22.0 - 25.0).sqrt());
        assert!(
            (d - point_segment_dist(end, Vec2::new(30.0, 0.0), Vec2::new(30.0, 10.0))).abs() < 1e-9
        );
        // Order does not matter.
        assert_eq!(
            r.dist_to_segment(Vec2::new(30.0, 0.0), Vec2::new(70.0, -5.0)),
            r.dist_to_segment(Vec2::new(70.0, -5.0), Vec2::new(30.0, 0.0))
        );
    }

    /// A nearly complete circle, split before publishing into two equal
    /// halves; the longer chord wins, the first on a tie.
    #[test]
    fn the_longest_arc_is_used_and_the_first_on_a_tie() {
        let c = Circle {
            centre: Vec2::new(20.0, 20.0),
            radius: 15.0,
        };
        let short = arc(c, 0.1, 0.5);
        let long = arc(c, PI + 0.05, PI - 0.05);
        let disc = |arcs: Vec<ArcPiece>| {
            let shape = BlockShape::Round {
                arcs,
                chords: vec![],
            };
            match BlockRegion::of((0, 0), &shape) {
                BlockRegion::Disc { circle, .. } => circle,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(disc(vec![short, long]), reconstruct(&long).unwrap());
        // Equal chords (exactly 30 m) through different circles: the first
        // in the list.
        let v = |x, y| Vec2::new(x, y);
        let first = ArcPiece {
            from: v(5.0, 20.0),
            mid: v(20.0, 5.0),
            to: v(35.0, 20.0),
        };
        let second = ArcPiece {
            from: v(5.0, 20.0),
            mid: v(20.0, 30.0),
            to: v(35.0, 20.0),
        };
        assert_eq!(disc(vec![first, second]), reconstruct(&first).unwrap());
        assert_eq!(disc(vec![second, first]), reconstruct(&second).unwrap());
        // A degenerate arc listed first is skipped.
        let flat = ArcPiece {
            from: v(0.0, 0.0),
            mid: v(1.0, 0.0),
            to: v(40.0, 0.0),
        };
        assert_eq!(disc(vec![flat, second]), reconstruct(&second).unwrap());
    }

    /// No arc reconstructs: the hull of every arc point and chord end.
    #[test]
    fn without_a_usable_arc_the_hull_is_used() {
        let t = Vec2::new(40.0, 20.0);
        let shape = BlockShape::Round {
            arcs: vec![ArcPiece {
                from: t,
                mid: t,
                to: t,
            }],
            chords: vec![],
        };
        assert_eq!(BlockRegion::of((1, 0), &shape), BlockRegion::Hull(vec![t]));
        assert!((block_dist_to_point((1, 0), &shape, Vec2::new(43.0, 24.0)) - 5.0).abs() < 1e-12);
        let seg = BlockShape::Round {
            arcs: vec![],
            chords: vec![(Vec2::new(40.0, 0.0), Vec2::new(40.0, 10.0))],
        };
        assert_eq!(
            block_dist_to_segment((1, 0), &seg, Vec2::new(30.0, 5.0), Vec2::new(35.0, 5.0)),
            5.0
        );
    }

    /// A2 (sprint 007 checkpoint 1 review): hull edges are measured with
    /// their ends in increasing `(x, y)` order, not in winding order. For
    /// this triangle and point the two orders give distances either side of
    /// `6 − 1e−9`; the canonical one is pinned for point and segment
    /// queries alike.
    #[test]
    fn hull_edges_are_measured_in_canonical_order() {
        let v = |x, y| Vec2::new(x, y);
        let (a, b, c) = (v(0.0, 0.0), v(13.0, 0.0), v(0.0, 27.0));
        let p = v(13.596010017653597, 12.592893712203583);
        let want = point_segment_dist(p, c, b);
        assert!((c.x, c.y) < (b.x, b.y));
        for order in [vec![a, b, c], vec![c, b, a], vec![b, a, c]] {
            let r = BlockRegion::of((0, 0), &BlockShape::Polygon(order));
            assert_eq!(r.dist_to_point(p).to_bits(), want.to_bits());
            assert_eq!(r.dist_to_segment(p, p).to_bits(), want.to_bits());
        }
        let r = BlockRegion::of((0, 0), &BlockShape::Polygon(vec![a, b, c]));
        let q = v(20.0, 30.0);
        assert_eq!(
            r.dist_to_segment(p, q).to_bits(),
            r.dist_to_segment(q, p).to_bits()
        );
    }

    /// A4: signed zeros do not split equal points, so a collinear hull
    /// keeps both its ends.
    #[test]
    fn signed_zeros_do_not_lose_a_hull_vertex() {
        let v = |x, y| Vec2::new(x, y);
        let shape = BlockShape::Polygon(vec![v(-0.0, 5.0), v(0.0, 0.0), v(0.0, 10.0)]);
        let BlockRegion::Hull(h) = BlockRegion::of((0, 0), &shape) else {
            panic!()
        };
        assert_eq!(h, vec![v(0.0, 0.0), v(0.0, 10.0)]);
        assert_eq!(block_dist_to_point((0, 0), &shape, v(3.0, -4.0)), 5.0);
    }

    /// A clipped polygon with repeated and collinear vertices.
    #[test]
    fn polygons_with_redundant_vertices() {
        let v = |x, y| Vec2::new(x, y);
        let shape = BlockShape::Polygon(vec![
            v(0.0, 0.0),
            v(5.0, 0.0),
            v(10.0, 0.0),
            v(10.0, 0.0),
            v(10.0, 10.0),
            v(0.0, 10.0),
        ]);
        let r = BlockRegion::of((0, 0), &shape);
        assert_eq!(
            r,
            BlockRegion::Hull(vec![v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0)])
        );
        assert_eq!(r.dist_to_point(v(5.0, 5.0)), 0.0);
        assert_eq!(r.dist_to_point(v(13.0, 14.0)), 5.0);
        assert_eq!(r.dist_to_segment(v(-5.0, 5.0), v(15.0, 5.0)), 0.0);
        assert_eq!(r.dist_to_segment(v(12.0, -5.0), v(12.0, 15.0)), 2.0);
    }
}
