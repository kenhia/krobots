//! Plane geometry in field coordinates (ref-6 §1).
//!
//! The origin is the field's top-left corner, x grows to the right and y
//! grows downward. Heading 0 points along +x and angles grow anticlockwise
//! as seen on screen, so the forward vector for heading `θ` is
//! `(cos θ, −sin θ)`.
//!
//! Shapes are closed sets: a boundary point belongs to the shape. Every
//! range, arc and radius boundary in the rules is inclusive (ref-6 §1).

use crate::maths;
use std::ops::{Add, Mul, Neg, Sub};

/// A point or a vector in metres.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec2 {
    /// Metres from the left edge.
    pub x: f64,
    /// Metres from the top edge.
    pub y: f64,
}

impl Vec2 {
    /// A point or vector.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// The forward vector for a heading (ref-6 §1): `(cos θ, −sin θ)`.
    pub fn from_heading(theta: f64) -> Self {
        Self::new(maths::cos(theta), -maths::sin(theta))
    }

    /// Dot product.
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y
    }

    /// The 2D cross product `self.x × o.y − self.y × o.x`.
    pub fn cross(self, o: Self) -> f64 {
        self.x * o.y - self.y * o.x
    }

    /// Length.
    pub fn len(self) -> f64 {
        maths::hypot(self.x, self.y)
    }

    /// Distance to another point.
    pub fn dist(self, o: Self) -> f64 {
        (self - o).len()
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f64> for Vec2 {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k)
    }
}

impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

/// An axis-aligned rectangle, closed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Top-left corner (smallest x and y).
    pub min: Vec2,
    /// Bottom-right corner (largest x and y).
    pub max: Vec2,
}

impl Rect {
    /// A rectangle from two opposite corners, in either order.
    pub fn from_corners(a: Vec2, b: Vec2) -> Self {
        Self {
            min: Vec2::new(maths::min(a.x, b.x), maths::min(a.y, b.y)),
            max: Vec2::new(maths::max(a.x, b.x), maths::max(a.y, b.y)),
        }
    }

    /// Width (x extent).
    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    /// Height (y extent).
    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }

    /// Centre point.
    pub fn centre(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    /// Whether the point is inside or on the boundary.
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    /// Whether `other` lies entirely inside this rectangle (boundaries may
    /// coincide).
    pub fn contains_rect(&self, other: &Rect) -> bool {
        self.contains(other.min) && self.contains(other.max)
    }

    /// Distance from a point to the rectangle (zero inside).
    pub fn dist_to_point(&self, p: Vec2) -> f64 {
        let dx = maths::max(maths::max(self.min.x - p.x, 0.0), p.x - self.max.x);
        let dy = maths::max(maths::max(self.min.y - p.y, 0.0), p.y - self.max.y);
        maths::hypot(dx, dy)
    }

    /// The four corners in order.
    pub fn corners(&self) -> [Vec2; 4] {
        [
            self.min,
            Vec2::new(self.max.x, self.min.y),
            self.max,
            Vec2::new(self.min.x, self.max.y),
        ]
    }

    /// The rectangle as a convex polygon; refused if it has no area or a
    /// coordinate is not finite.
    pub fn to_polygon(&self) -> Result<ConvexPolygon, PolygonError> {
        ConvexPolygon::new(self.corners().to_vec())
    }

    /// Whether every coordinate is finite and the area is positive.
    pub fn is_proper(&self) -> bool {
        [self.min.x, self.min.y, self.max.x, self.max.y]
            .iter()
            .all(|c| c.is_finite())
            && self.width() > 0.0
            && self.height() > 0.0
    }

    /// Whether two closed rectangles share a region of positive area.
    pub fn overlaps_interior(&self, o: &Rect) -> bool {
        self.min.x < o.max.x && o.min.x < self.max.x && self.min.y < o.max.y && o.min.y < self.max.y
    }
}

/// A circle, closed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    /// Centre.
    pub centre: Vec2,
    /// Radius in metres.
    pub radius: f64,
}

impl Circle {
    /// Distance from a point to the disc (zero inside).
    pub fn dist_to_point(&self, p: Vec2) -> f64 {
        maths::max(self.centre.dist(p) - self.radius, 0.0)
    }

    /// Distance from a segment to the disc (zero if they meet).
    pub fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        maths::max(point_segment_dist(self.centre, a, b) - self.radius, 0.0)
    }
}

/// Why a polygon was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolygonError {
    /// Fewer than three vertices.
    TooFewVertices,
    /// Zero area, or repeated vertices.
    Degenerate,
    /// Not convex, or not simple (edges cross or the outline is traced
    /// more than once).
    NotConvex,
    /// A coordinate is NaN or infinite.
    NonFinite,
}

/// A convex polygon, closed. Vertices are stored anticlockwise in the usual
/// mathematical sense of the `(x, y)` coordinates (positive signed area).
#[derive(Clone, Debug, PartialEq)]
pub struct ConvexPolygon {
    vertices: Vec<Vec2>,
}

impl ConvexPolygon {
    /// Builds a convex polygon, accepting either winding.
    ///
    /// After the winding is normalised, every vertex other than an edge's
    /// own two must lie strictly on the interior side of that edge. That
    /// refuses concave outlines and also self-intersecting ones that turn
    /// consistently (a five-point star, a triangle traced twice), which a
    /// test of consecutive turns alone lets through (K4, sprint 001
    /// checkpoint 1). A redundant collinear vertex is refused as degenerate
    /// rather than silently dropped: a field-authoring convention, stricter
    /// than ruleset §2 requires.
    pub fn new(mut vertices: Vec<Vec2>) -> Result<Self, PolygonError> {
        let n = vertices.len();
        if n < 3 {
            return Err(PolygonError::TooFewVertices);
        }
        if vertices
            .iter()
            .any(|v| !v.x.is_finite() || !v.y.is_finite())
        {
            return Err(PolygonError::NonFinite);
        }
        let area2: f64 = (0..n)
            .map(|i| vertices[i].cross(vertices[(i + 1) % n]))
            .sum();
        if area2.abs() <= f64::EPSILON {
            return Err(PolygonError::Degenerate);
        }
        if area2 < 0.0 {
            vertices.reverse();
        }
        for i in 0..n {
            let a = vertices[i];
            let b = vertices[(i + 1) % n];
            if a == b {
                return Err(PolygonError::Degenerate);
            }
            for (k, &v) in vertices.iter().enumerate() {
                if k == i || k == (i + 1) % n {
                    continue;
                }
                let side = (b - a).cross(v - a);
                if side == 0.0 {
                    return Err(PolygonError::Degenerate);
                }
                if side < 0.0 {
                    return Err(PolygonError::NotConvex);
                }
            }
        }
        Ok(Self { vertices })
    }

    /// The vertices, positive-area winding.
    pub fn vertices(&self) -> &[Vec2] {
        &self.vertices
    }

    /// The edges as `(start, end)` pairs.
    pub fn edges(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        let n = self.vertices.len();
        (0..n).map(move |i| (self.vertices[i], self.vertices[(i + 1) % n]))
    }

    /// Whether the point is inside or on the boundary.
    pub fn contains(&self, p: Vec2) -> bool {
        self.edges().all(|(a, b)| (b - a).cross(p - a) >= 0.0)
    }

    /// Distance from a point to the polygon (zero inside).
    pub fn dist_to_point(&self, p: Vec2) -> f64 {
        if self.contains(p) {
            return 0.0;
        }
        self.edges()
            .map(|(a, b)| point_segment_dist(p, a, b))
            .fold(f64::INFINITY, maths::min)
    }

    /// The nearest point of the polygon's boundary to `p`.
    pub fn closest_boundary_point(&self, p: Vec2) -> Vec2 {
        let mut best = self.vertices[0];
        let mut best_d = f64::INFINITY;
        for (a, b) in self.edges() {
            let ab = b - a;
            let t = maths::clamp((p - a).dot(ab) / ab.dot(ab), 0.0, 1.0);
            let q = a + ab * t;
            let d = p.dist(q);
            if d < best_d {
                best_d = d;
                best = q;
            }
        }
        best
    }

    /// Distance from a segment to the polygon (zero if they meet).
    pub fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        if self.contains(a) || self.contains(b) {
            return 0.0;
        }
        let mut best = f64::INFINITY;
        for (p, q) in self.edges() {
            best = maths::min(best, segment_segment_dist(a, b, p, q));
        }
        best
    }

    /// Axis-aligned bounding box.
    pub fn bounds(&self) -> Rect {
        let mut min = self.vertices[0];
        let mut max = self.vertices[0];
        for v in &self.vertices[1..] {
            min = Vec2::new(maths::min(min.x, v.x), maths::min(min.y, v.y));
            max = Vec2::new(maths::max(max.x, v.x), maths::max(max.y, v.y));
        }
        Rect { min, max }
    }
}

/// Distance from point `p` to segment `ab`.
pub fn point_segment_dist(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = b - a;
    let len2 = ab.dot(ab);
    if len2 == 0.0 {
        return p.dist(a);
    }
    let t = maths::clamp((p - a).dot(ab) / len2, 0.0, 1.0);
    p.dist(a + ab * t)
}

/// Which side of the line through `p` and `q` the point `r` is on: the
/// cross product `(q − p) × (r − p)`, always evaluated from the
/// lexicographically smaller endpoint and negated if the arguments came the
/// other way round. Rounding then cannot depend on the order the segment's
/// endpoints are given in (review M5).
fn orient(p: Vec2, q: Vec2, r: Vec2) -> f64 {
    if (p.x, p.y) <= (q.x, q.y) {
        (q - p).cross(r - p)
    } else {
        -(p - q).cross(r - q)
    }
}

/// Whether closed segments `ab` and `cd` share a point. The verdict does not
/// depend on endpoint order or on which segment is given first.
pub fn segments_intersect(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let d1 = orient(a, b, c);
    let d2 = orient(a, b, d);
    let d3 = orient(c, d, a);
    let d4 = orient(c, d, b);
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
    {
        return true;
    }
    // Collinear cases: once the cross product is zero, test the point
    // against the segment's inclusive coordinate bounds. Reconstructing it
    // by projection would round, and the rounding depends on which end the
    // segment starts from (K6, sprint 001 checkpoint 1).
    (d1 == 0.0 && within_bounds(c, a, b))
        || (d2 == 0.0 && within_bounds(d, a, b))
        || (d3 == 0.0 && within_bounds(a, c, d))
        || (d4 == 0.0 && within_bounds(b, c, d))
}

/// Whether `p` lies in the closed bounding box of segment `ab`.
fn within_bounds(p: Vec2, a: Vec2, b: Vec2) -> bool {
    p.x >= maths::min(a.x, b.x)
        && p.x <= maths::max(a.x, b.x)
        && p.y >= maths::min(a.y, b.y)
        && p.y <= maths::max(a.y, b.y)
}

/// Distance between closed segments `ab` and `cd`.
pub fn segment_segment_dist(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f64 {
    if segments_intersect(a, b, c, d) {
        return 0.0;
    }
    maths::min(
        maths::min(
            maths::min(point_segment_dist(a, c, d), point_segment_dist(b, c, d)),
            point_segment_dist(c, a, b),
        ),
        point_segment_dist(d, a, b),
    )
}

/// A static obstacle's shape (ruleset §2: circles and convex polygons in v0).
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A disc.
    Circle(Circle),
    /// A convex polygon; rectangles and triangles are polygons.
    Polygon(ConvexPolygon),
}

impl Shape {
    /// Distance from a point to the shape (zero inside).
    pub fn dist_to_point(&self, p: Vec2) -> f64 {
        match self {
            Shape::Circle(c) => c.dist_to_point(p),
            Shape::Polygon(poly) => poly.dist_to_point(p),
        }
    }

    /// Distance from a segment to the shape (zero if they meet).
    pub fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        match self {
            Shape::Circle(c) => c.dist_to_segment(a, b),
            Shape::Polygon(poly) => poly.dist_to_segment(a, b),
        }
    }

    /// Axis-aligned bounding box.
    pub fn bounds(&self) -> Rect {
        match self {
            Shape::Circle(c) => Rect {
                min: c.centre - Vec2::new(c.radius, c.radius),
                max: c.centre + Vec2::new(c.radius, c.radius),
            },
            Shape::Polygon(poly) => poly.bounds(),
        }
    }

    /// Whether the shape and the closed rectangle share at least one point.
    /// Touching counts.
    pub fn meets_rect(&self, r: &Rect) -> bool {
        match self {
            Shape::Circle(c) => r.dist_to_point(c.centre) <= c.radius,
            Shape::Polygon(poly) => !separated(poly.vertices(), &r.corners(), false),
        }
    }

    /// Whether the shape and the closed rectangle share a region of positive
    /// area. Touching along an edge or at a corner does not count.
    pub fn overlaps_rect_interior(&self, r: &Rect) -> bool {
        match self {
            Shape::Circle(c) => r.dist_to_point(c.centre) < c.radius,
            Shape::Polygon(poly) => !separated(poly.vertices(), &r.corners(), true),
        }
    }
}

/// Separating-axis test on closed convex polygons: true when they share at
/// least one point.
pub fn polygons_meet(a: &ConvexPolygon, b: &ConvexPolygon) -> bool {
    !separated(a.vertices(), b.vertices(), false)
}

/// True when two convex polygons share a region of positive area.
pub fn polygons_overlap_interior(a: &ConvexPolygon, b: &ConvexPolygon) -> bool {
    !separated(a.vertices(), b.vertices(), true)
}

/// Separating-axis test on two convex vertex lists, which may be degenerate
/// (a zero-area rectangle is a segment or a point, still convex). Axes come
/// from every non-zero edge of both lists, plus x and y; an extra axis can
/// only find a separation that is real.
fn separated(a: &[Vec2], b: &[Vec2], touching_separates: bool) -> bool {
    let edge_axes = |v: &[Vec2]| -> Vec<Vec2> {
        let n = v.len();
        (0..n)
            .map(|i| v[(i + 1) % n] - v[i])
            .filter(|e| e.x != 0.0 || e.y != 0.0)
            .map(|e| Vec2::new(-e.y, e.x))
            .collect()
    };
    let mut axes = edge_axes(a);
    axes.extend(edge_axes(b));
    axes.push(Vec2::new(1.0, 0.0));
    axes.push(Vec2::new(0.0, 1.0));
    axes.into_iter().any(|axis| {
        let (amin, amax) = project(a, axis);
        let (bmin, bmax) = project(b, axis);
        if touching_separates {
            amax <= bmin || bmax <= amin
        } else {
            amax < bmin || bmax < amin
        }
    })
}

fn project(vertices: &[Vec2], axis: Vec2) -> (f64, f64) {
    vertices
        .iter()
        .map(|v| v.dot(axis))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), d| {
            (maths::min(lo, d), maths::max(hi, d))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn heading_zero_is_plus_x_and_quarter_turn_is_up_the_screen() {
        let f = Vec2::from_heading(0.0);
        assert!(close(f.x, 1.0) && close(f.y, 0.0));
        // Anticlockwise on screen with y down: +π/2 points toward −y.
        let up = Vec2::from_heading(PI / 2.0);
        assert!(close(up.x, 0.0) && close(up.y, -1.0));
        // −π/2 is toward +y.
        let down = Vec2::from_heading(-PI / 2.0);
        assert!(close(down.y, 1.0));
    }

    #[test]
    fn polygon_accepts_either_winding_and_refuses_concave() {
        let tri = vec![
            Vec2::new(3.0, 1.0),
            Vec2::new(17.0, 4.0),
            Vec2::new(8.0, 13.0),
        ];
        let mut rev = tri.clone();
        rev.reverse();
        assert!(ConvexPolygon::new(tri).is_ok());
        assert!(ConvexPolygon::new(rev).is_ok());
        let dart = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(5.0, 2.0),
            Vec2::new(5.0, 10.0),
        ];
        assert_eq!(ConvexPolygon::new(dart), Err(PolygonError::NotConvex));
        let line = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(2.0, 2.0),
        ];
        assert_eq!(ConvexPolygon::new(line), Err(PolygonError::Degenerate));
        assert_eq!(
            ConvexPolygon::new(vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0)]),
            Err(PolygonError::TooFewVertices)
        );
    }

    fn both_windings(points: &[(f64, f64)]) -> [Vec<Vec2>; 2] {
        let v: Vec<Vec2> = points.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
        let mut r = v.clone();
        r.reverse();
        [v, r]
    }

    #[test]
    fn k4_self_intersecting_polygons_are_refused() {
        // A five-point star: consistent turns, nonzero area, crossing edges.
        let star = [
            (100.0, 103.0),
            (104.0, 103.0),
            (101.0, 100.0),
            (102.0, 105.0),
            (103.0, 100.0),
        ];
        // A triangle traced twice.
        let twice = [
            (0.0, 0.0),
            (10.0, 0.0),
            (0.0, 10.0),
            (0.0, 0.0),
            (10.0, 0.0),
            (0.0, 10.0),
        ];
        for pts in [&star[..], &twice[..]] {
            for v in both_windings(pts) {
                assert!(ConvexPolygon::new(v.clone()).is_err(), "{v:?}");
            }
        }
    }

    #[test]
    fn k4_non_finite_vertices_are_refused() {
        let v = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(f64::NAN, 0.0),
            Vec2::new(0.0, 10.0),
        ];
        assert_eq!(ConvexPolygon::new(v), Err(PolygonError::NonFinite));
        let v = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(f64::INFINITY, 0.0),
            Vec2::new(0.0, 10.0),
        ];
        assert_eq!(ConvexPolygon::new(v), Err(PolygonError::NonFinite));
    }

    #[test]
    fn k6_collinear_contact_does_not_depend_on_direction_or_argument_order() {
        let h = (Vec2::new(0.0, 0.0), Vec2::new(49.0, 0.0));
        let v = (Vec2::new(1.0, 0.0), Vec2::new(1.0, 5.0));
        for (a, b) in [h, (h.1, h.0)] {
            for (c, d) in [v, (v.1, v.0)] {
                assert!(segments_intersect(a, b, c, d), "{a:?}{b:?} {c:?}{d:?}");
                assert!(segments_intersect(c, d, a, b), "{c:?}{d:?} {a:?}{b:?}");
                assert_eq!(segment_segment_dist(a, b, c, d), 0.0);
            }
        }
        // Coincident endpoints.
        let p = Vec2::new(3.0, 4.0);
        assert!(segments_intersect(
            p,
            Vec2::new(9.0, 9.0),
            p,
            Vec2::new(-2.0, 7.0)
        ));
        // Overlapping collinear segments, every orientation.
        let s = (Vec2::new(0.0, 0.0), Vec2::new(10.0, 10.0));
        let t = (Vec2::new(5.0, 5.0), Vec2::new(20.0, 20.0));
        for (a, b) in [s, (s.1, s.0)] {
            for (c, d) in [t, (t.1, t.0)] {
                assert!(segments_intersect(a, b, c, d));
                assert!(segments_intersect(c, d, a, b));
            }
        }
        // Collinear and disjoint.
        assert!(!segments_intersect(
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(3.0, 0.0)
        ));
    }

    #[test]
    fn distances_are_zero_inside_and_on_the_boundary() {
        let r = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(10.0, 10.0));
        let p = r.to_polygon().unwrap();
        assert_eq!(p.dist_to_point(Vec2::new(10.0, 5.0)), 0.0);
        assert!(close(p.dist_to_point(Vec2::new(13.0, 14.0)), 5.0));
        assert!(close(r.dist_to_point(Vec2::new(13.0, 14.0)), 5.0));
        let c = Circle {
            centre: Vec2::new(0.0, 0.0),
            radius: 5.0,
        };
        assert_eq!(c.dist_to_point(Vec2::new(3.0, 4.0)), 0.0);
        assert!(close(c.dist_to_point(Vec2::new(6.0, 8.0)), 5.0));
        // A segment passing the circle at distance 7 from the centre.
        assert!(close(
            c.dist_to_segment(Vec2::new(-10.0, 7.0), Vec2::new(10.0, 7.0)),
            2.0
        ));
        // A segment crossing the square.
        assert_eq!(
            p.dist_to_segment(Vec2::new(-5.0, 5.0), Vec2::new(15.0, 5.0)),
            0.0
        );
        assert!(close(
            p.dist_to_segment(Vec2::new(-5.0, 13.0), Vec2::new(15.0, 13.0)),
            3.0
        ));
    }

    #[test]
    fn touching_meets_but_does_not_overlap() {
        let a = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(10.0, 10.0));
        let b = Rect::from_corners(Vec2::new(10.0, 0.0), Vec2::new(20.0, 10.0));
        let sa = Shape::Polygon(a.to_polygon().unwrap());
        assert!(sa.meets_rect(&b));
        assert!(!sa.overlaps_rect_interior(&b));
        let c = Shape::Circle(Circle {
            centre: Vec2::new(25.0, 5.0),
            radius: 5.0,
        });
        assert!(c.meets_rect(&b));
        assert!(!c.overlaps_rect_interior(&b));
        let far = Rect::from_corners(Vec2::new(31.0, 0.0), Vec2::new(40.0, 10.0));
        assert!(!c.meets_rect(&far));
    }

    /// M5: C lies exactly on AB (e = 2^-46); the forward cross product is
    /// zero but the reversed one used to round to −3.6e-12, on D's side, and
    /// the intersection vanished. Every endpoint and argument order agrees.
    #[test]
    fn m5_orientation_does_not_depend_on_endpoint_order() {
        let e = 1.0 / (1u64 << 46) as f64;
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(100.0, 300.0);
        let c = Vec2::new(1.0 + e, 3.0 + 3.0 * e);
        let d = Vec2::new(1.0 + e, 4.0);
        let mut verdicts = Vec::new();
        for (p, q) in [(a, b), (b, a)] {
            for (r, s) in [(c, d), (d, c)] {
                verdicts.push(segments_intersect(p, q, r, s));
                verdicts.push(segments_intersect(r, s, p, q));
            }
        }
        assert_eq!(verdicts, vec![true; 8]);
        assert_eq!(orient(a, b, c), -orient(b, a, c));
    }
}
