//! Beam geometry and accuracy (ref-8 §4.5, ruleset v9 §5.1): where a beam
//! first meets something, and the chance it hits an enemy it meets. The
//! segment decides who may fire and what a contact means for the tick
//! (`segment.rs`, step 5); this module is pure geometry and arithmetic.

use crate::field::Field;
use crate::geom::{Circle, ConvexPolygon, Shape, Vec2};

/// The purpose word for a beam's accuracy draw (ref-8 §4.9 [council]: "Beam
/// accuracy, lob scatter radius and lob scatter direction have distinct draw
/// purposes").
pub const BEAM_ACCURACY_PURPOSE: u64 = 0x6265_616d_5f68_6974; // "beam_hit"

/// A uniform draw in `[0, 1)` from a derived seed: its top 53 bits as a
/// binary fraction, so every value is exact and 1 is never reached.
pub fn unit_draw(seed: u64) -> f64 {
    (seed >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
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
/// vector) meets the closed disc, a tangent included; `0` if `from` is in
/// it; `None` if it never does.
pub fn ray_circle(from: Vec2, dir: Vec2, c: &Circle) -> Option<f64> {
    let oc = c.centre - from;
    let along = oc.dot(dir);
    let across = oc.cross(dir);
    if across.abs() > c.radius {
        return None;
    }
    let half = (c.radius * c.radius - across * across).max(0.0).sqrt();
    let exit = along + half;
    if exit < 0.0 {
        return None;
    }
    Some((along - half).max(0.0))
}

/// The least `t ≥ 0` at which the ray meets the closed convex polygon, a
/// touch at a vertex or along an edge included; `0` if `from` is in it.
pub fn ray_polygon(from: Vec2, dir: Vec2, p: &ConvexPolygon) -> Option<f64> {
    // Inside is the left of every edge (positive-area winding): for edge
    // `a → b`, `(b − a) × (x − a) ≥ 0`. Along the ray that is
    // `f0 + t·k ≥ 0`.
    let mut enter = f64::NEG_INFINITY;
    let mut exit = f64::INFINITY;
    for (a, b) in p.edges() {
        let e = b - a;
        let f0 = e.cross(from - a);
        let k = e.cross(dir);
        if k == 0.0 {
            if f0 < 0.0 {
                return None;
            }
            continue;
        }
        let t = -f0 / k;
        if k > 0.0 {
            enter = enter.max(t);
        } else {
            exit = exit.min(t);
        }
    }
    if enter > exit || exit < 0.0 {
        return None;
    }
    Some(enter.max(0.0))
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
    axis(from.x, dir.x, width).min(axis(from.y, dir.y, height))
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
    let obstacle = field
        .obstacles
        .iter()
        .filter_map(|o| ray_shape(from, dir, &o.shape))
        .chain(closed_pads.iter().filter_map(|c| ray_circle(from, dir, c)))
        .fold(f64::INFINITY, f64::min);
    let edge = ray_edge(from, dir, field.width, field.height);
    // The nearest footprint, by contact distance and then centre distance;
    // `tied` if another matches both exactly.
    let mut best: Option<(f64, f64, usize)> = None;
    let mut tied = false;
    for u in units {
        let Some(d) = ray_circle(
            from,
            dir,
            &Circle {
                centre: u.centre,
                radius: u.radius,
            },
        ) else {
            continue;
        };
        if d > range {
            continue;
        }
        let c = from.dist(u.centre);
        match best {
            None => best = Some((d, c, u.key)),
            Some((bd, bc, _)) => {
                if (d, c) < (bd, bc) {
                    best = Some((d, c, u.key));
                    tied = false;
                } else if d == bd && c == bc {
                    tied = true;
                }
            }
        }
    }
    let wall = obstacle.min(edge);
    match best {
        Some((d, _, key)) if d < wall => {
            if tied {
                Contact::Tie { distance: d }
            } else {
                Contact::Unit { key, distance: d }
            }
        }
        _ if wall > range => Contact::Nothing,
        _ if obstacle <= edge => Contact::Obstacle { distance: obstacle },
        _ => Contact::Edge { distance: edge },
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
        let cat = Catalogue::ref8();
        let acc = cat.beam_accuracy;
        assert_eq!(acc, BeamAccuracy::ref8());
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
        let acc = BeamAccuracy::ref8();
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

    #[test]
    fn draws_are_in_the_half_open_unit_interval() {
        assert_eq!(unit_draw(0), 0.0);
        assert!(unit_draw(u64::MAX) < 1.0);
        assert_eq!(unit_draw(1 << 63), 0.5);
    }
}
