//! Plane geometry in field coordinates (ref-4 §1).
//!
//! The origin is the field's top-left corner, x grows to the right and y
//! grows downward. Heading 0 points along +x and angles grow anticlockwise
//! as seen on screen, so the forward vector for heading `θ` is
//! `(cos θ, −sin θ)`.
//!
//! Shapes are closed sets: a boundary point belongs to the shape. Every
//! range, arc and radius boundary in the rules is inclusive (ref-4 §1).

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

    /// The forward vector for a heading (ref-4 §1): `(cos θ, −sin θ)`.
    pub fn from_heading(theta: f64) -> Self {
        Self::new(theta.cos(), -theta.sin())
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
        self.x.hypot(self.y)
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
            min: Vec2::new(a.x.min(b.x), a.y.min(b.y)),
            max: Vec2::new(a.x.max(b.x), a.y.max(b.y)),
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
        let dx = (self.min.x - p.x).max(0.0).max(p.x - self.max.x);
        let dy = (self.min.y - p.y).max(0.0).max(p.y - self.max.y);
        dx.hypot(dy)
    }

    /// The four corners in order, as a convex polygon.
    pub fn to_polygon(&self) -> ConvexPolygon {
        ConvexPolygon::new(vec![
            self.min,
            Vec2::new(self.max.x, self.min.y),
            self.max,
            Vec2::new(self.min.x, self.max.y),
        ])
        .expect("a rectangle with positive area is a convex polygon")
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
        (self.centre.dist(p) - self.radius).max(0.0)
    }

    /// Distance from a segment to the disc (zero if they meet).
    pub fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        (point_segment_dist(self.centre, a, b) - self.radius).max(0.0)
    }
}

/// Why a polygon was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolygonError {
    /// Fewer than three vertices.
    TooFewVertices,
    /// Zero area, or repeated vertices.
    Degenerate,
    /// Not convex.
    NotConvex,
}

/// A convex polygon, closed. Vertices are stored anticlockwise in the usual
/// mathematical sense of the `(x, y)` coordinates (positive signed area).
#[derive(Clone, Debug, PartialEq)]
pub struct ConvexPolygon {
    vertices: Vec<Vec2>,
}

impl ConvexPolygon {
    /// Builds a convex polygon, accepting either winding. Collinear vertices
    /// are refused as degenerate rather than silently dropped.
    pub fn new(mut vertices: Vec<Vec2>) -> Result<Self, PolygonError> {
        let n = vertices.len();
        if n < 3 {
            return Err(PolygonError::TooFewVertices);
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
            let c = vertices[(i + 2) % n];
            if a == b {
                return Err(PolygonError::Degenerate);
            }
            let turn = (b - a).cross(c - b);
            if turn == 0.0 {
                return Err(PolygonError::Degenerate);
            }
            if turn < 0.0 {
                return Err(PolygonError::NotConvex);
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
            .fold(f64::INFINITY, f64::min)
    }

    /// Distance from a segment to the polygon (zero if they meet).
    pub fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        if self.contains(a) || self.contains(b) {
            return 0.0;
        }
        let mut best = f64::INFINITY;
        for (p, q) in self.edges() {
            best = best.min(segment_segment_dist(a, b, p, q));
        }
        best
    }

    /// Axis-aligned bounding box.
    pub fn bounds(&self) -> Rect {
        let mut min = self.vertices[0];
        let mut max = self.vertices[0];
        for v in &self.vertices[1..] {
            min = Vec2::new(min.x.min(v.x), min.y.min(v.y));
            max = Vec2::new(max.x.max(v.x), max.y.max(v.y));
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
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.dist(a + ab * t)
}

/// Whether closed segments `ab` and `cd` share a point.
pub fn segments_intersect(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let d1 = (b - a).cross(c - a);
    let d2 = (b - a).cross(d - a);
    let d3 = (d - c).cross(a - c);
    let d4 = (d - c).cross(b - c);
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
    {
        return true;
    }
    (d1 == 0.0 && point_segment_dist(c, a, b) == 0.0)
        || (d2 == 0.0 && point_segment_dist(d, a, b) == 0.0)
        || (d3 == 0.0 && point_segment_dist(a, c, d) == 0.0)
        || (d4 == 0.0 && point_segment_dist(b, c, d) == 0.0)
}

/// Distance between closed segments `ab` and `cd`.
pub fn segment_segment_dist(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f64 {
    if segments_intersect(a, b, c, d) {
        return 0.0;
    }
    point_segment_dist(a, c, d)
        .min(point_segment_dist(b, c, d))
        .min(point_segment_dist(c, a, b))
        .min(point_segment_dist(d, a, b))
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
            Shape::Polygon(poly) => polygons_meet(poly, &r.to_polygon()),
        }
    }

    /// Whether the shape and the closed rectangle share a region of positive
    /// area. Touching along an edge or at a corner does not count.
    pub fn overlaps_rect_interior(&self, r: &Rect) -> bool {
        match self {
            Shape::Circle(c) => r.dist_to_point(c.centre) < c.radius,
            Shape::Polygon(poly) => polygons_overlap_interior(poly, &r.to_polygon()),
        }
    }
}

/// Separating-axis test on closed convex polygons: true when they share at
/// least one point.
pub fn polygons_meet(a: &ConvexPolygon, b: &ConvexPolygon) -> bool {
    !has_separating_axis(a, b, false)
}

/// True when two convex polygons share a region of positive area.
pub fn polygons_overlap_interior(a: &ConvexPolygon, b: &ConvexPolygon) -> bool {
    !has_separating_axis(a, b, true)
}

fn has_separating_axis(a: &ConvexPolygon, b: &ConvexPolygon, touching_separates: bool) -> bool {
    for poly in [a, b] {
        for (p, q) in poly.edges() {
            let axis = Vec2::new(-(q - p).y, (q - p).x);
            let (amin, amax) = project(a, axis);
            let (bmin, bmax) = project(b, axis);
            let separated = if touching_separates {
                amax <= bmin || bmax <= amin
            } else {
                amax < bmin || bmax < amin
            };
            if separated {
                return true;
            }
        }
    }
    false
}

fn project(poly: &ConvexPolygon, axis: Vec2) -> (f64, f64) {
    poly.vertices()
        .iter()
        .map(|v| v.dot(axis))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), d| {
            (lo.min(d), hi.max(d))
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
        // −π/2 is toward +y (gate 3's inward heading, ref-4 §9.1).
        let down = Vec2::from_heading(-PI / 2.0);
        assert!(close(down.y, 1.0));
    }

    #[test]
    fn polygon_accepts_either_winding_and_refuses_concave() {
        let tri = vec![
            Vec2::new(1100.0, 150.0),
            Vec2::new(1200.0, 170.0),
            Vec2::new(1130.0, 260.0),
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

    #[test]
    fn distances_are_zero_inside_and_on_the_boundary() {
        let r = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(10.0, 10.0));
        let p = r.to_polygon();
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
        let sa = Shape::Polygon(a.to_polygon());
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
}
