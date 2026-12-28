//! Beam geometry and accuracy (ref-8 §4.5, ruleset v9 §5.1): where a beam
//! first meets something, and the chance it hits an enemy it meets. The
//! segment decides who may fire and what a contact means for the tick
//! (`segment.rs`, step 5); this module is pure geometry and arithmetic.

use crate::field::Field;
use crate::geom::{Circle, ConvexPolygon, Shape, Vec2};
use krobots_api::maths;

/// The purpose word for a beam's accuracy draw (ref-8 §4.9 [council]: "Beam
/// accuracy, lob scatter radius and lob scatter direction have distinct draw
/// purposes").
pub const BEAM_ACCURACY_PURPOSE: u64 = 0x6265_616d_5f68_6974; // "beam_hit"

/// The spatial tolerance of beam geometry, metres (ref-8 §4.5 [council]):
/// "a spatial discrepancy of at most `1e-9 m` is treated as equality when
/// testing boundary contact, maximum range and contact ties."
pub const BEAM_EPSILON: f64 = 1e-9;

/// A uniform draw in `[0, 1)` from a derived seed: its top 53 bits as a
/// binary fraction, so every value is exact and 1 is never reached.
pub fn unit_draw(seed: u64) -> f64 {
    (seed >> 11) as f64 * 1.0 / (1u64 << 53) as f64
}

/// The target's speed across the beam: `|v × u|` for the beam's unit
/// direction `u` (ref-8 §4.5; the shooter's own motion does not count).
pub fn crossing_speed(target_velocity: Vec2, dir: Vec2) -> f64 {
    target_velocity.cross(dir).abs()
}

/// A footprint a beam may meet: a unit that blocks beams this tick (not the
/// firer, not protected, not disabled). `key` is the caller's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    /// The caller's identity for it.
    pub key: usize,
    /// Centre.
    pub centre: Vec2,
    /// Radius.
    pub radius: f64,
}

/// What a beam meets first within its range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Contact {
    /// Nothing within range: the beam ends at its maximum range.
    Nothing,
    /// A static obstacle or a closed launch pad, at `distance`.
    Obstacle {
        /// From the firing unit's centre to the point of contact.
        distance: f64,
    },
    /// The field edge.
    Edge {
        /// From the firing unit's centre to the edge.
        distance: f64,
    },
    /// One footprint, selected by the first-contact rule.
    Unit {
        /// The footprint's key.
        key: usize,
        /// From the firing unit's centre to the first point of contact.
        distance: f64,
    },
    /// Two or more footprints met at the same distance whose centres are
    /// also the same distance away: "the beam ends without a hit or a foul".
    Tie {
        /// The distance of the contact.
        distance: f64,
    },
}

/// The least `t ≥ 0` at which the ray `from + t·dir` (with `dir` a unit
/// vector) meets the closed disc; `0` if `from` is in it; `None` if it never
/// does. A ray whose clearance from the centre is within [`BEAM_EPSILON`] of
/// the radius, on either side, is tangent: its half-chord is zero (ref-8
/// §4.5 [council]: "A ray within this tolerance of tangency is treated as
/// tangent").
pub fn ray_circle(from: Vec2, dir: Vec2, c: &Circle) -> Option<f64> {
    let oc = c.centre - from;
    let along = oc.dot(dir);
    let across = oc.cross(dir).abs();
    let half = if (across - c.radius).abs() <= BEAM_EPSILON {
        0.0
    } else if across > c.radius {
        return None;
    } else {
        (c.radius * c.radius - across * across).sqrt()
    };
    let exit = along + half;
    if exit < -BEAM_EPSILON {
        return None;
    }
    Some(maths::max(along - half, 0.0))
}

/// The least `t ≥ 0` at which the ray meets the closed convex polygon, a
/// touch at a vertex or along an edge included; `0` if `from` is in it.
///
/// Two calculations, and the earlier wins (C1, korg:5562). The exact
/// clipping interval: the greatest exact entry and the least exact exit
/// over every edge's supporting line. And near-tangent contact, measured as
/// a spatial distance: a vertex within [`BEAM_EPSILON`] of the ray is met
/// where the ray passes it, and an origin within the tolerance of the
/// boundary is a contact at `0`. Every candidate is a minimum or maximum
/// over the whole vertex set, so the answer does not depend on which vertex
/// is listed first.
pub fn ray_polygon(from: Vec2, dir: Vec2, p: &ConvexPolygon) -> Option<f64> {
    // Inside is the left of every edge (positive-area winding): for edge
    // `a → b`, `(b − a) × (x − a) ≥ 0`. Along the ray that is `f0 + t·k`.
    let mut exact: Option<f64> = {
        let mut enter = f64::NEG_INFINITY;
        let mut exit = f64::INFINITY;
        let mut parallel_outside = false;
        for (a, b) in p.edges() {
            let e = b - a;
            let f0 = e.cross(from - a);
            let k = e.cross(dir);
            if k == 0.0 {
                parallel_outside |= f0 < 0.0;
            } else if k > 0.0 {
                enter = maths::max(enter, -f0 / k);
            } else {
                exit = maths::min(exit, -f0 / k);
            }
        }
        (!parallel_outside && enter <= exit && exit >= 0.0).then(|| maths::max(enter, 0.0))
    };
    let mut take = |t: f64| exact = Some(exact.map_or(t, |e| maths::min(e, t)));
    for &v in p.vertices() {
        let ov = v - from;
        let along = ov.dot(dir);
        // A vertex behind the origin is covered by the origin's own
        // distance test below (D2, korg:5564).
        if ov.cross(dir).abs() <= BEAM_EPSILON && along >= 0.0 {
            take(along);
        }
    }
    if p.edges()
        .any(|(a, b)| segment_distance(from, a, b) <= BEAM_EPSILON)
    {
        take(0.0);
    }
    exact
}

/// The distance from `x` to the segment `a`–`b`.
fn segment_distance(x: Vec2, a: Vec2, b: Vec2) -> f64 {
    let e = b - a;
    let s = maths::clamp((x - a).dot(e) / e.dot(e), 0.0, 1.0);
    x.dist(a + e * s)
}

/// Where a ray from inside the field leaves it.
pub fn ray_edge(from: Vec2, dir: Vec2, width: f64, height: f64) -> f64 {
    let axis = |p: f64, d: f64, size: f64| {
        if d > 0.0 {
            (size - p) / d
        } else if d < 0.0 {
            -p / d
        } else {
            f64::INFINITY
        }
    };
    maths::min(axis(from.x, dir.x, width), axis(from.y, dir.y, height))
}

/// Where a ray meets a static obstacle.
fn ray_shape(from: Vec2, dir: Vec2, s: &Shape) -> Option<f64> {
    match s {
        Shape::Circle(c) => ray_circle(from, dir, c),
        Shape::Polygon(p) => ray_polygon(from, dir, p),
    }
}

/// The first thing a beam from `from` along heading `dir` (a unit vector)
/// meets within `range` (ref-8 §4.5): an obstacle or closed launch pad, the
/// field edge, or a footprint, a tangent and a contact exactly at range
/// included. Ties at the same distance: an obstacle or the edge before a
/// footprint; between footprints, the one whose centre is nearer `from`; if
/// that is equal too, [`Contact::Tie`]. The answer does not depend on the
/// order of `units`, the field's obstacles or `closed_pads`.
pub fn first_contact(
    from: Vec2,
    dir: Vec2,
    range: f64,
    field: &Field,
    closed_pads: &[Circle],
    units: &[Footprint],
) -> Contact {
    // Every candidate's contact distance, a contact within the tolerance
    // of maximum range canonicalised to the range; beyond it, none.
    let reach = |d: f64| {
        if (d - range).abs() <= BEAM_EPSILON {
            Some(range)
        } else if d < range {
            Some(d)
        } else {
            None
        }
    };
    let obstacle = field
        .obstacles
        .iter()
        .filter_map(|o| ray_shape(from, dir, &o.shape))
        .chain(closed_pads.iter().filter_map(|c| ray_circle(from, dir, c)))
        .filter_map(reach)
        .fold(f64::INFINITY, maths::min);
    let edge = reach(ray_edge(from, dir, field.width, field.height)).unwrap_or(f64::INFINITY);
    let met: Vec<(f64, &Footprint)> = units
        .iter()
        .filter_map(|u| {
            let c = Circle {
                centre: u.centre,
                radius: u.radius,
            };
            ray_circle(from, dir, &c).and_then(reach).map(|d| (d, u))
        })
        .collect();
    // The nearest group: every candidate within the tolerance of the least
    // contact distance, measured against that least distance, not pairwise,
    // so the group does not depend on the order candidates are listed in.
    let least = met
        .iter()
        .map(|(d, _)| *d)
        .fold(maths::min(obstacle, edge), maths::min);
    if least == f64::INFINITY {
        return Contact::Nothing;
    }
    let near = |d: f64| d - least <= BEAM_EPSILON;
    // An obstacle or the edge in the nearest group takes precedence.
    if near(obstacle) {
        return Contact::Obstacle { distance: obstacle };
    }
    if near(edge) {
        return Contact::Edge { distance: edge };
    }
    let group: Vec<(f64, f64, usize)> = met
        .iter()
        .filter(|(d, _)| near(*d))
        .map(|(d, u)| (*d, from.dist(u.centre), u.key))
        .collect();
    let centre = group.iter().map(|g| g.1).fold(f64::INFINITY, maths::min);
    let nearest: Vec<&(f64, f64, usize)> = group
        .iter()
        .filter(|g| g.1 - centre <= BEAM_EPSILON)
        .collect();
    match nearest.as_slice() {
        [(d, _, key)] => Contact::Unit {
            key: *key,
            distance: *d,
        },
        _ => Contact::Tie { distance: least },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{BeamAccuracy, Catalogue, Chassis};
    use crate::field::Obstacle;
    use crate::geom::Rect;
    use std::f64::consts::PI;

    fn open(obstacles: Vec<Obstacle>) -> Field {
        Field {
            name: "open".into(),
            width: 1000.0,
            height: 600.0,
            gates: vec![],
            obstacles,
        }
    }

    fn at(key: usize, x: f64, y: f64, r: f64) -> Footprint {
        Footprint {
            key,
            centre: Vec2::new(x, y),
            radius: r,
        }
    }

    fn east() -> Vec2 {
        Vec2::from_heading(0.0)
    }

    const O: Vec2 = Vec2::new(100.0, 300.0);

    #[test]
    fn a_ray_meets_a_circle_at_its_first_boundary_point_and_a_tangent_counts() {
        let c = Circle {
            centre: Vec2::new(150.0, 300.0),
            radius: 8.0,
        };
        assert_eq!(ray_circle(O, east(), &c), Some(42.0));
        // Tangent: the centre 8 m off the line.
        let t = Circle {
            centre: Vec2::new(150.0, 308.0),
            radius: 8.0,
        };
        assert_eq!(ray_circle(O, east(), &t), Some(50.0));
        let miss = Circle {
            centre: Vec2::new(150.0, 308.5),
            radius: 8.0,
        };
        assert_eq!(ray_circle(O, east(), &miss), None);
        // Behind the ray: never met.
        let behind = Circle {
            centre: Vec2::new(50.0, 300.0),
            radius: 8.0,
        };
        assert_eq!(ray_circle(O, east(), &behind), None);
    }

    #[test]
    fn a_ray_meets_a_polygon_at_its_first_boundary_point_vertex_and_edge_included() {
        let sq = Rect::from_corners(Vec2::new(200.0, 290.0), Vec2::new(220.0, 310.0))
            .to_polygon()
            .unwrap();
        assert_eq!(ray_polygon(O, east(), &sq), Some(100.0));
        // Along the top edge (y = 290) and touching a corner.
        let top = Rect::from_corners(Vec2::new(200.0, 300.0), Vec2::new(220.0, 320.0))
            .to_polygon()
            .unwrap();
        assert_eq!(ray_polygon(O, east(), &top), Some(100.0));
        let corner = Rect::from_corners(Vec2::new(200.0, 200.0), Vec2::new(300.0, 300.0))
            .to_polygon()
            .unwrap();
        let diag =
            (Vec2::new(200.0, 200.0) - Vec2::new(100.0, 100.0)) * (1.0 / 2f64.sqrt() / 100.0);
        let t = ray_polygon(Vec2::new(100.0, 100.0), diag, &corner).unwrap();
        assert!((t - 100.0 * 2f64.sqrt()).abs() < 1e-9);
        // Clear of it: never met; behind: never met.
        let below = Rect::from_corners(Vec2::new(200.0, 300.5), Vec2::new(220.0, 320.0))
            .to_polygon()
            .unwrap();
        assert_eq!(ray_polygon(O, east(), &below), None);
        assert_eq!(ray_polygon(O, -east(), &sq), None);
    }

    #[test]
    fn the_field_edge_is_where_the_ray_leaves() {
        assert_eq!(ray_edge(O, east(), 1000.0, 600.0), 900.0);
        assert_eq!(
            ray_edge(O, Vec2::from_heading(PI / 2.0), 1000.0, 600.0),
            300.0
        );
    }

    /// ref-8 §4.5 [council]: "including a tangent contact or a contact
    /// exactly at maximum range"; beyond it, the beam ends with nothing.
    #[test]
    fn a_contact_exactly_at_range_counts_and_one_beyond_does_not() {
        let f = open(vec![]);
        let u = [at(7, 158.0, 300.0, 8.0)];
        assert_eq!(
            first_contact(O, east(), 50.0, &f, &[], &u),
            Contact::Unit {
                key: 7,
                distance: 50.0
            }
        );
        assert_eq!(
            first_contact(O, east(), 49.5, &f, &[], &u),
            Contact::Nothing
        );
        // A tangent at range.
        let t = [at(3, 150.0, 292.0, 8.0)];
        assert_eq!(
            first_contact(O, east(), 50.0, &f, &[], &t),
            Contact::Unit {
                key: 3,
                distance: 50.0
            }
        );
    }

    /// ref-8 §4.5: "an obstacle or the field edge takes precedence over a
    /// unit" at exactly the same distance; a nearer unit is met first; a
    /// closed launch pad "counts as an obstacle".
    #[test]
    fn an_obstacle_or_pad_wins_a_tie_and_a_nearer_unit_is_met_first() {
        let wall = Obstacle {
            number: 1,
            shape: Shape::Polygon(
                Rect::from_corners(Vec2::new(150.0, 250.0), Vec2::new(170.0, 350.0))
                    .to_polygon()
                    .unwrap(),
            ),
        };
        let f = open(vec![wall]);
        let tie = [at(1, 158.0, 300.0, 8.0)];
        assert_eq!(
            first_contact(O, east(), 150.0, &f, &[], &tie),
            Contact::Obstacle { distance: 50.0 }
        );
        let near = [at(1, 149.0, 300.0, 8.0)];
        assert_eq!(
            first_contact(O, east(), 150.0, &f, &[], &near),
            Contact::Unit {
                key: 1,
                distance: 41.0
            }
        );
        let pad = Circle {
            centre: Vec2::new(130.0, 300.0),
            radius: 12.0,
        };
        assert_eq!(
            first_contact(O, east(), 150.0, &f, &[pad], &near),
            Contact::Obstacle { distance: 18.0 }
        );
        // The edge, at 900 m, with a long range and nothing else.
        assert_eq!(
            first_contact(O, east(), 1000.0, &open(vec![]), &[], &[]),
            Contact::Edge { distance: 900.0 }
        );
        assert_eq!(
            first_contact(
                O,
                east(),
                900.0,
                &open(vec![]),
                &[],
                &[at(2, 1010.0, 300.0, 10.0)]
            ),
            Contact::Edge { distance: 900.0 },
            "the edge wins a tie with a footprint"
        );
    }

    /// ref-8 §4.5: "between two footprints, the one whose centre is nearer
    /// the firing unit's centre is met first; if that is also equal, the
    /// beam ends without a hit or a foul [...] Team and array order never
    /// decide it."
    #[test]
    fn footprints_met_at_one_distance_go_by_centre_then_tie() {
        let f = open(vec![]);
        // Footprints met at exactly the same distance with the same centre
        // distance: mirror images about the beam.
        let up = at(5, 160.0, 294.0, 10.0);
        let down = at(6, 160.0, 306.0, 10.0);
        for units in [vec![up, down], vec![down, up]] {
            assert_eq!(
                first_contact(O, east(), 150.0, &f, &[], &units),
                Contact::Tie { distance: 52.0 }
            );
        }
        // Same contact distance, different centre distance: the nearer
        // centre, whichever is listed first.
        let near = at(8, 150.0, 300.0, 8.0);
        let far = at(9, 150.0 + 10.0, 300.0, 18.0);
        for units in [vec![near, far], vec![far, near]] {
            assert_eq!(
                first_contact(O, east(), 150.0, &f, &[], &units),
                Contact::Unit {
                    key: 8,
                    distance: 42.0
                }
            );
        }
        // A tie broken by a nearer footprint is no tie.
        let first = at(4, 120.0, 300.0, 8.0);
        assert_eq!(
            first_contact(O, east(), 150.0, &f, &[], &[up, down, first]),
            Contact::Unit {
                key: 4,
                distance: 12.0
            }
        );
    }

    /// ref-8 §4.5's half-range table, from the catalogue's chassis radii
    /// and the scout's: M standing 63%, L 94.5%, S 39.4%, S crossing at 3
    /// m/tick 15.8%, XS scout crossing at 3.5 m/tick 8.6%.
    #[test]
    fn the_half_range_table() {
        let cat = Catalogue::ref9();
        let acc = cat.beam_accuracy;
        assert_eq!(acc, BeamAccuracy::ref9());
        let r = |c| cat.chassis(c).radius;
        let half = |radius: f64, vt: f64| acc.chance(radius, 75.0, 150.0, vt);
        let pct = |p: f64| (p * 1000.0).round() / 10.0;
        assert_eq!(pct(half(r(Chassis::M), 0.0)), 63.0);
        assert_eq!(pct(half(r(Chassis::L), 0.0)), 94.5);
        assert_eq!(pct(half(r(Chassis::S), 0.0)), 39.4);
        assert_eq!(pct(half(r(Chassis::S), 3.0)), 15.8);
        assert_eq!(pct(half(cat.scout.radius, 3.5)), 8.6);
        // Every beam: half range is half range.
        for (_, b) in cat.beams() {
            assert_eq!(acc.chance(8.0, b.range / 2.0, b.range, 0.0), 0.63);
        }
    }

    /// "p is then held between 0.05 and 0.95."
    #[test]
    fn the_chance_is_held_between_five_and_ninety_five_percent() {
        let acc = BeamAccuracy::ref9();
        assert_eq!(acc.chance(12.0, 0.0, 150.0, 0.0), 0.95);
        assert_eq!(acc.chance(3.0, 150.0, 150.0, 10.0), 0.05);
    }

    /// `vt` is the speed across the beam, not toward or away from it.
    #[test]
    fn only_the_speed_across_the_beam_counts() {
        let d = east();
        assert_eq!(crossing_speed(Vec2::new(3.0, 0.0), d), 0.0);
        assert_eq!(crossing_speed(Vec2::new(-3.0, 0.0), d), 0.0);
        assert_eq!(crossing_speed(Vec2::new(0.0, 3.0), d), 3.0);
        assert_eq!(crossing_speed(Vec2::new(0.0, -3.0), d), 3.0);
        assert!((crossing_speed(Vec2::new(3.0, 4.0), d) - 4.0).abs() < 1e-12);
    }

    /// B1 (korg:5560), Astra's first fixture: two M footprints touching at
    /// (200, 300), a beam west from (300, 300) along their common tangent.
    /// ref-8 §4.5 v9: equal contact and equal centre distances, so "the
    /// beam ends without a hit or a foul". The same mirrored east, and
    /// turned to run up the screen; both listing orders each time.
    #[test]
    fn an_exact_tangent_tie_is_a_tie_in_every_direction_and_order() {
        let f = open(vec![]);
        let cases = [
            (
                Vec2::new(300.0, 300.0),
                PI,
                (200.0, 292.0),
                (200.0, 308.0),
                100.0,
            ),
            (
                Vec2::new(100.0, 300.0),
                0.0,
                (200.0, 292.0),
                (200.0, 308.0),
                100.0,
            ),
            (
                Vec2::new(200.0, 500.0),
                PI / 2.0,
                (192.0, 300.0),
                (208.0, 300.0),
                200.0,
            ),
            (
                Vec2::new(200.0, 100.0),
                -PI / 2.0,
                (192.0, 300.0),
                (208.0, 300.0),
                200.0,
            ),
        ];
        for (from, heading, a, b, want) in cases {
            let dir = Vec2::from_heading(heading);
            let (a, b) = (at(1, a.0, a.1, 8.0), at(2, b.0, b.1, 8.0));
            for units in [[a, b], [b, a]] {
                match first_contact(from, dir, 300.0, &f, &[], &units) {
                    Contact::Tie { distance } => {
                        assert!((distance - want).abs() <= BEAM_EPSILON, "{distance}")
                    }
                    other => panic!("{heading}: {other:?}"),
                }
            }
            // Either alone is met: the tangent counts.
            for u in [a, b] {
                match first_contact(from, dir, 300.0, &f, &[], &[u]) {
                    Contact::Unit { key, distance } => {
                        assert_eq!(key, u.key);
                        assert!((distance - want).abs() <= BEAM_EPSILON, "{distance}");
                    }
                    other => panic!("{heading}, alone {}: {other:?}", u.key),
                }
            }
        }
    }

    /// B1, Astra's second fixture: a B1 (150 m) at `atan2(3, 4)` from (100,
    /// 300) first meets an M centred at (220, 202) at (220, 210), exactly
    /// 150 m away: "a contact exactly at maximum range" counts, and the
    /// distance is reported as the range.
    #[test]
    fn a_contact_at_exactly_maximum_range_off_axis_counts() {
        let f = open(vec![]);
        let dir = Vec2::from_heading(maths::atan2(3.0, 4.0));
        let u = [at(4, 220.0, 202.0, 8.0)];
        assert_eq!(
            first_contact(Vec2::new(100.0, 300.0), dir, 150.0, &f, &[], &u),
            Contact::Unit {
                key: 4,
                distance: 150.0
            }
        );
        // Comfortably short of it: nothing.
        assert_eq!(
            first_contact(Vec2::new(100.0, 300.0), dir, 149.9999, &f, &[], &u),
            Contact::Nothing
        );
    }

    /// B1: a beam commanded along a polygon's edge touches it (ref-8 §4.5:
    /// "including a tangent contact"), west along the top edge and east
    /// along the bottom one; a beam 1 µm clear of the edge does not.
    #[test]
    fn a_beam_along_a_polygon_edge_meets_it() {
        let wall = Obstacle {
            number: 1,
            shape: Shape::Polygon(
                Rect::from_corners(Vec2::new(200.0, 290.0), Vec2::new(220.0, 310.0))
                    .to_polygon()
                    .unwrap(),
            ),
        };
        let f = open(vec![wall]);
        let west = Vec2::from_heading(PI);
        match first_contact(Vec2::new(300.0, 290.0), west, 200.0, &f, &[], &[]) {
            Contact::Obstacle { distance } => assert!((distance - 80.0).abs() <= BEAM_EPSILON),
            other => panic!("{other:?}"),
        }
        match first_contact(Vec2::new(100.0, 310.0), east(), 200.0, &f, &[], &[]) {
            Contact::Obstacle { distance } => assert!((distance - 100.0).abs() <= BEAM_EPSILON),
            other => panic!("{other:?}"),
        }
        assert_eq!(
            first_contact(Vec2::new(300.0, 289.999_999), west, 200.0, &f, &[], &[]),
            Contact::Nothing
        );
    }

    /// B1: outside the tolerance nothing changes. A footprint 1 µm off the
    /// tangent is missed; of two footprints 1 µm apart in contact distance
    /// the nearer is met, in either order.
    #[test]
    fn separations_outside_the_tolerance_are_kept() {
        let f = open(vec![]);
        let west = Vec2::from_heading(PI);
        let from = Vec2::new(300.0, 300.0);
        assert_eq!(
            first_contact(
                from,
                west,
                250.0,
                &f,
                &[],
                &[at(1, 200.0, 308.000_001, 8.0)]
            ),
            Contact::Nothing
        );
        let a = at(3, 150.0, 300.0, 8.0);
        let b = at(4, 150.000_001, 300.0, 8.0);
        for units in [[a, b], [b, a]] {
            match first_contact(from, west, 300.0, &f, &[], &units) {
                Contact::Unit { key: 4, .. } => {}
                other => panic!("{other:?}"),
            }
        }
    }

    /// C1 (korg:5562), Astra's fixture: a B1 (150 m) from (100,
    /// 299.999999985) grazes the upper-left corner (245, 300) of the
    /// rectangle (245, 300)–(277, 332) within `1e-9 m`, at 145 m; an M at
    /// (248, 292) is tangent at about 148 m. ref-8 §4.5 [council]: "A ray
    /// within this tolerance of tangency is treated as tangent", and the
    /// result "must not [...] depend on collection order". The rectangle
    /// stops the beam at 145 m for every cyclic rotation of its vertex
    /// list, in both windings, with and without the M.
    #[test]
    fn a_grazed_polygon_vertex_stops_the_beam_whatever_the_vertex_order() {
        let heading = -((300.0 - 299.999_999_985) - 1e-9) / (145.0 - 1e-9);
        let dir = Vec2::from_heading(heading);
        let from = Vec2::new(100.0, 299.999_999_985);
        let corners = [
            Vec2::new(245.0, 300.0),
            Vec2::new(277.0, 300.0),
            Vec2::new(277.0, 332.0),
            Vec2::new(245.0, 332.0),
        ];
        let m = [at(1, 248.0, 292.0, 8.0)];
        for reverse in [false, true] {
            for r in 0..4 {
                let mut vs: Vec<Vec2> = (0..4).map(|i| corners[(i + r) % 4]).collect();
                if reverse {
                    vs.reverse();
                }
                let wall = Obstacle {
                    number: 1,
                    shape: Shape::Polygon(ConvexPolygon::new(vs.clone()).unwrap()),
                };
                let d = match &wall.shape {
                    Shape::Polygon(p) => ray_polygon(from, dir, p).expect("grazed"),
                    Shape::Circle(_) => unreachable!(),
                };
                assert!((d - 145.0).abs() < 1e-6, "{vs:?}: {d}");
                let f = open(vec![wall]);
                for units in [&m[..], &[]] {
                    match first_contact(from, dir, 150.0, &f, &[], units) {
                        Contact::Obstacle { distance } => {
                            assert!((distance - 145.0).abs() < 1e-6, "{vs:?}")
                        }
                        other => panic!("{vs:?} with {} units: {other:?}", units.len()),
                    }
                }
            }
        }
    }

    /// C1: the vertex rule does not reach past the tolerance. The same
    /// rectangle with the firer 1 µm higher (further from the corner) is
    /// missed, in every rotation.
    #[test]
    fn a_polygon_vertex_missed_by_more_than_the_tolerance_is_missed() {
        let from = Vec2::new(100.0, 299.999_999);
        let corners = [
            Vec2::new(245.0, 300.0),
            Vec2::new(277.0, 300.0),
            Vec2::new(277.0, 332.0),
            Vec2::new(245.0, 332.0),
        ];
        for r in 0..4 {
            let vs: Vec<Vec2> = (0..4).map(|i| corners[(i + r) % 4]).collect();
            let p = ConvexPolygon::new(vs).unwrap();
            assert_eq!(ray_polygon(from, east(), &p), None);
        }
    }

    /// D2 (korg:5564): a vertex just behind the origin, within the
    /// tolerance of the ray's line but farther than the tolerance from the
    /// origin itself, is not met: the ray starts at its origin. Here the
    /// vertex is 0.9e-9 m behind and 0.9e-9 m beside it, 1.27e-9 m away.
    #[test]
    fn a_vertex_behind_the_origin_is_not_met() {
        let from = Vec2::new(100.0, 300.0);
        let v = Vec2::new(100.0 - 0.9e-9, 300.0 - 0.9e-9);
        assert!(from.dist(v) > BEAM_EPSILON);
        let p =
            ConvexPolygon::new(vec![v, Vec2::new(95.0, 295.0), Vec2::new(90.0, 299.9)]).unwrap();
        assert_eq!(ray_polygon(from, east(), &p), None);
    }

    #[test]
    fn draws_are_in_the_half_open_unit_interval() {
        assert_eq!(unit_draw(0), 0.0);
        assert!(unit_draw(u64::MAX) < 1.0);
        assert_eq!(unit_draw(1 << 63), 0.5);
    }
}
