//! Plain helpers for team code (ref-10 §1 T11 [council]). They work on the
//! values they are given and nothing else: no hidden-world visibility or
//! path query belongs here.
//!
//! The other helpers a team needs live with their types:
//! [`crate::movement::wrap_heading`], [`crate::geom::Vec2::from_heading`]
//! (the forward vector), [`crate::sensing::BroadcastCell::of`] (which cell
//! a point is in) and [`crate::sensing::BroadcastCell::bounds`] and
//! [`crate::sensing::BroadcastCell::centre`] (the inverse).

use crate::geom::Vec2;
use crate::maths;
use crate::movement::wrap_heading;

/// The heading from `a` to `b` (ref-10 §1 T11 [council]): "The heading from
/// point A to a distinct point B is `wrap_heading(atan2(−(By − Ay), Bx −
/// Ax))`, in `[−π, π)`. Coincident points have no direction. The heading
/// helper returns no heading for that case."
///
/// Coincident means exactly equal coordinates; two points any distance
/// apart, however small, have a heading.
pub fn heading_to(a: Vec2, b: Vec2) -> Option<f64> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dx == 0.0 && dy == 0.0 {
        return None;
    }
    Some(wrap_heading(maths::atan2(-dy, dx)))
}

/// The signed turn from heading `from` to heading `to`, in `[−π, π)`
/// (ref-10 §1 T11 [council]): "The signed turn from heading a to heading b
/// is `wrap_heading(b − a)`." Positive is anticlockwise on screen.
pub fn signed_turn(from: f64, to: f64) -> f64 {
    wrap_heading(to - from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensing::BroadcastCell;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn heading_to_follows_the_screen_convention() {
        let o = Vec2::new(10.0, 10.0);
        // +x is heading 0; y grows down the screen, so "up" is +π/2.
        assert_eq!(heading_to(o, Vec2::new(20.0, 10.0)), Some(0.0));
        assert_eq!(heading_to(o, Vec2::new(10.0, 0.0)), Some(FRAC_PI_2));
        assert_eq!(heading_to(o, Vec2::new(10.0, 20.0)), Some(-FRAC_PI_2));
        // Straight left is −π, never +π: the range is [−π, π).
        assert_eq!(heading_to(o, Vec2::new(0.0, 10.0)), Some(-PI));
        // The forward vector of the heading points back at the target.
        let b = Vec2::new(13.0, 6.0);
        let f = Vec2::from_heading(heading_to(o, b).unwrap());
        let d = b - o;
        assert!((f.x - d.x / d.len()).abs() < 1e-12 && (f.y - d.y / d.len()).abs() < 1e-12);
    }

    #[test]
    fn coincident_points_have_no_heading() {
        let o = Vec2::new(3.5, -2.0);
        assert_eq!(heading_to(o, o), None);
        // Signed zeros are the same point.
        assert_eq!(heading_to(Vec2::new(0.0, 0.0), Vec2::new(-0.0, -0.0)), None);
        // Any separation at all has a heading: the next double up.
        let next = f64::from_bits(3.5f64.to_bits() + 1);
        assert_eq!(heading_to(o, Vec2::new(next, -2.0)), Some(0.0));
    }

    #[test]
    fn signed_turn_is_the_short_way_round() {
        assert_eq!(signed_turn(0.0, FRAC_PI_2), FRAC_PI_2);
        assert_eq!(signed_turn(FRAC_PI_2, 0.0), -FRAC_PI_2);
        // Across the ±π seam: from just below π to just above −π is a
        // small anticlockwise turn.
        let t = signed_turn(PI - 0.1, -PI + 0.1);
        assert!((t - 0.2).abs() < 1e-12);
        // Exactly half a turn comes out as −π.
        assert_eq!(signed_turn(0.0, PI), -PI);
    }

    #[test]
    fn cell_bounds_invert_cell_membership() {
        let (w, h) = (1600.0, 1200.0);
        for row in 0..4u8 {
            for column in 0..4u8 {
                let c = BroadcastCell { row, column };
                let b = c.bounds(w, h);
                assert_eq!(
                    b.min,
                    Vec2::new(f64::from(column) * 400.0, f64::from(row) * 300.0)
                );
                assert_eq!(b.max, b.min + Vec2::new(400.0, 300.0));
                // The centre and the minimum corner are in the cell...
                assert_eq!(BroadcastCell::of(c.centre(w, h), w, h), c);
                assert_eq!(BroadcastCell::of(b.min, w, h), c);
                // ...and an internal right or bottom edge is the next cell's.
                if column < 3 {
                    let next = BroadcastCell {
                        row,
                        column: column + 1,
                    };
                    assert_eq!(BroadcastCell::of(Vec2::new(b.max.x, b.min.y), w, h), next);
                }
                if row < 3 {
                    let below = BroadcastCell {
                        row: row + 1,
                        column,
                    };
                    assert_eq!(BroadcastCell::of(Vec2::new(b.min.x, b.max.y), w, h), below);
                }
            }
        }
        // The outer right and bottom edges belong to the last column and row.
        assert_eq!(
            BroadcastCell::of(Vec2::new(w, h), w, h),
            BroadcastCell { row: 3, column: 3 }
        );
        assert_eq!(
            BroadcastCell { row: 1, column: 2 }.centre(w, h),
            Vec2::new(1000.0, 450.0)
        );
    }

    fn next_down(x: f64) -> f64 {
        f64::from_bits(x.to_bits() - 1)
    }

    /// H5: fractional field dimensions whose quarters are not exact. Every
    /// cell's calculated minimum is in that cell, and the double just below
    /// an internal boundary is in the cell before it.
    #[test]
    fn cell_membership_and_bounds_agree_on_fractional_fields() {
        for (w, h) in [(1400.1, 900.7), (1234.567, 987.65), (1000.3, 700.9)] {
            for i in 1..=3u8 {
                let bx = BroadcastCell::boundary(i, w);
                let by = BroadcastCell::boundary(i, h);
                let at = BroadcastCell::of(Vec2::new(bx, by), w, h);
                assert_eq!((at.row, at.column), (i, i), "{w} x {h}, line {i}");
                let before = BroadcastCell::of(Vec2::new(next_down(bx), next_down(by)), w, h);
                assert_eq!((before.row, before.column), (i - 1, i - 1));
            }
            for row in 0..4u8 {
                for column in 0..4u8 {
                    let c = BroadcastCell { row, column };
                    let b = c.bounds(w, h);
                    assert_eq!(BroadcastCell::of(b.min, w, h), c);
                    assert_eq!(BroadcastCell::of(c.centre(w, h), w, h), c);
                }
            }
            // The outer edges are exactly the field's.
            let last = BroadcastCell { row: 3, column: 3 }.bounds(w, h);
            assert_eq!(last.max, Vec2::new(w, h));
            assert_eq!(
                BroadcastCell::of(last.max, w, h),
                BroadcastCell { row: 3, column: 3 }
            );
        }
        // Astra's case: W = 1400.1, column 3's minimum.
        let x = BroadcastCell::boundary(3, 1400.1);
        assert_eq!(x, 1050.0749999999998);
        assert_eq!(
            BroadcastCell::of(Vec2::new(x, 0.0), 1400.1, 900.0).column,
            3
        );
    }
}
