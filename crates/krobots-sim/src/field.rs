//! The field: bounds, static obstacles and gates (ruleset §2, ref-6 §1 and
//! §9.1).
//!
//! A field is data. [`Field::crossroads`] is the ref-6 example field; the
//! validity checks every field must pass are in [`crate::validity`].

use crate::geom::{ConvexPolygon, PolygonError, Rect, Shape, Vec2};
use krobots_api::maths;
use std::f64::consts::{FRAC_PI_2, PI};

/// A gate's inward direction. ref-6 §9.1 [council]: "In V0, gate areas are
/// axis-aligned rectangles and their inward headings are one of `+x`, `−x`,
/// `+y` or `−y`."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inward {
    /// Heading 0, toward +x.
    PlusX,
    /// Heading π, toward −x.
    MinusX,
    /// Heading −π/2, toward +y (down the screen).
    PlusY,
    /// Heading +π/2, toward −y (up the screen).
    MinusY,
}

impl Inward {
    /// The heading in radians (ref-6 §1 convention).
    pub fn heading(self) -> f64 {
        match self {
            Inward::PlusX => 0.0,
            Inward::MinusX => PI,
            Inward::PlusY => -FRAC_PI_2,
            Inward::MinusY => FRAC_PI_2,
        }
    }

    /// The exact unit vector, free of the rounding in `cos π`.
    pub fn vector(self) -> Vec2 {
        match self {
            Inward::PlusX => Vec2::new(1.0, 0.0),
            Inward::MinusX => Vec2::new(-1.0, 0.0),
            Inward::PlusY => Vec2::new(0.0, 1.0),
            Inward::MinusY => Vec2::new(0.0, -1.0),
        }
    }
}

/// Sorts pads into deployment order (ref-6 §9.1): furthest along the inward
/// heading first, then by the other coordinate ascending.
pub fn order_pads(pads: &mut [Vec2], inward: Inward) {
    let key = |p: &Vec2| -> (f64, f64) {
        match inward {
            Inward::PlusX => (-p.x, p.y),
            Inward::MinusX => (p.x, p.y),
            Inward::PlusY => (-p.y, p.x),
            Inward::MinusY => (p.y, p.x),
        }
    };
    // `total_cmp`, so a non-finite pad (which validation refuses) cannot
    // panic the sort.
    pads.sort_by(|a, b| {
        let (ka, kb) = (key(a), key(b));
        ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
    });
}

/// A gate: where one team's units emerge.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    /// The gate's number on its field (1-based, as ref-6 numbers them).
    pub number: u32,
    /// The gate area: a non-blocking marking on the ground.
    pub area: Rect,
    /// The direction units face when they appear.
    pub inward: Inward,
    /// Pad centres in deployment order.
    pub pads: Vec<Vec2>,
}

impl Gate {
    /// A gate whose area is cut into square cells of side `cell`, with a pad
    /// at the centre of each cell, ordered by [`order_pads`].
    ///
    /// Inputs that cannot make a sensible grid (a cell size that is not
    /// finite and positive, an area that is not proper, fewer than one cell
    /// either way, or more than [`MAX_CELL_PADS`] cells in either dimension
    /// or in all) give a gate with no pads, which field validation then
    /// refuses, rather than a panic, a huge allocation or a long empty loop
    /// (review M4).
    pub fn with_cell_pads(number: u32, area: Rect, inward: Inward, cell: f64) -> Self {
        let cols = (area.width() / cell).round();
        let rows = (area.height() / cell).round();
        let max = MAX_CELL_PADS as f64;
        let sensible = cell.is_finite()
            && cell > 0.0
            && area.is_proper()
            && (1.0..=max).contains(&cols)
            && (1.0..=max).contains(&rows)
            && cols * rows <= max;
        let (cols, rows) = if sensible {
            (cols as usize, rows as usize)
        } else {
            (0, 0)
        };
        let mut pads = Vec::with_capacity(cols * rows);
        for c in 0..cols {
            for r in 0..rows {
                pads.push(Vec2::new(
                    area.min.x + cell * (c as f64 + 0.5),
                    area.min.y + cell * (r as f64 + 0.5),
                ));
            }
        }
        order_pads(&mut pads, inward);
        Self {
            number,
            area,
            inward,
            pads,
        }
    }

    /// The gate area's centre.
    pub fn centre(&self) -> Vec2 {
        self.area.centre()
    }
}

/// The most cells [`Gate::with_cell_pads`] will lay out.
pub const MAX_CELL_PADS: usize = 10_000;

/// A static obstacle. It blocks movement and line of sight (ruleset §2).
#[derive(Clone, Debug, PartialEq)]
pub struct Obstacle {
    /// The obstacle's number on its field (1-based, as ref-6 numbers them).
    /// A global identifier: never shown to a controller (ruleset §6.2).
    pub number: u32,
    /// Its shape.
    pub shape: Shape,
}

/// A field.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// The field's name; part of every recorded result (ruleset §10.3).
    pub name: String,
    /// Width in metres (x extent from the origin).
    pub width: f64,
    /// Height in metres (y extent from the origin).
    pub height: f64,
    /// Gates, in field order.
    pub gates: Vec<Gate>,
    /// Static obstacles. Closed launch pads are not among them (ref-6 §2.1).
    pub obstacles: Vec<Obstacle>,
}

impl Field {
    /// The field's bounds as a rectangle.
    pub fn bounds(&self) -> Rect {
        Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(self.width, self.height))
    }

    /// The diagonal length.
    pub fn diagonal(&self) -> f64 {
        maths::hypot(self.width, self.height)
    }

    /// The gate with this number. Gate numbers are unique in a valid field
    /// (ref-6 §9.1); with duplicates this returns the first.
    pub fn gate(&self, number: u32) -> Option<&Gate> {
        self.gates.iter().find(|g| g.number == number)
    }

    /// "Crossroads" (ref-6 §9.1): 1400 m × 900 m, three gates, eleven
    /// obstacles.
    pub fn crossroads() -> Self {
        const CELL: f64 = 30.0;
        let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
        let block = |n, x0, y0, x1, y1| Obstacle {
            number: n,
            shape: Shape::Polygon(
                rect(x0, y0, x1, y1)
                    .to_polygon()
                    .expect("Crossroads blocks have area"),
            ),
        };
        let disc = |n, x, y, r| Obstacle {
            number: n,
            shape: Shape::Circle(crate::geom::Circle {
                centre: Vec2::new(x, y),
                radius: r,
            }),
        };
        let tri = |n, a: (f64, f64), b: (f64, f64), c: (f64, f64)| Obstacle {
            number: n,
            shape: Shape::Polygon(polygon(&[a, b, c]).expect("Crossroads triangles are convex")),
        };
        Self {
            name: "Crossroads".into(),
            width: 1400.0,
            height: 900.0,
            gates: vec![
                Gate::with_cell_pads(1, rect(30.0, 390.0, 210.0, 510.0), Inward::PlusX, CELL),
                Gate::with_cell_pads(2, rect(1190.0, 390.0, 1370.0, 510.0), Inward::MinusX, CELL),
                Gate::with_cell_pads(3, rect(610.0, 20.0, 790.0, 140.0), Inward::PlusY, CELL),
            ],
            obstacles: vec![
                block(1, 620.0, 380.0, 780.0, 520.0),
                block(2, 360.0, 200.0, 390.0, 420.0),
                block(3, 1010.0, 480.0, 1040.0, 700.0),
                block(4, 560.0, 180.0, 700.0, 210.0),
                disc(5, 450.0, 650.0, 60.0),
                disc(6, 950.0, 250.0, 60.0),
                disc(7, 700.0, 720.0, 45.0),
                disc(8, 250.0, 300.0, 35.0),
                disc(9, 1150.0, 600.0, 35.0),
                tri(10, (1100.0, 150.0), (1200.0, 170.0), (1130.0, 260.0)),
                tri(11, (200.0, 700.0), (300.0, 730.0), (230.0, 810.0)),
            ],
        }
    }
}

/// A convex polygon from `(x, y)` pairs.
pub fn polygon(points: &[(f64, f64)]) -> Result<ConvexPolygon, PolygonError> {
    ConvexPolygon::new(points.iter().map(|&(x, y)| Vec2::new(x, y)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts(v: &[(f64, f64)]) -> Vec<Vec2> {
        v.iter().map(|&(x, y)| Vec2::new(x, y)).collect()
    }

    /// Every pad of every gate, from the ref-6 §9.1 table as written:
    /// gate 1 columns x = 195 … 45, gate 2 columns x = 1205 … 1355, each
    /// with y = 405 … 495 within a column; gate 3 rows y = 125 … 35, each
    /// with x = 625 … 775 within a row.
    #[test]
    fn k9_all_72_pads_match_ref6_in_order() {
        let f = Field::crossroads();
        let ys = [405.0, 435.0, 465.0, 495.0];
        let column_major = |xs: [f64; 6]| -> Vec<Vec2> {
            xs.iter()
                .flat_map(|&x| ys.iter().map(move |&y| Vec2::new(x, y)))
                .collect()
        };
        assert_eq!(
            f.gate(1).unwrap().pads,
            column_major([195.0, 165.0, 135.0, 105.0, 75.0, 45.0])
        );
        assert_eq!(
            f.gate(2).unwrap().pads,
            column_major([1205.0, 1235.0, 1265.0, 1295.0, 1325.0, 1355.0])
        );
        let xs = [625.0, 655.0, 685.0, 715.0, 745.0, 775.0];
        let gate3: Vec<Vec2> = [125.0, 95.0, 65.0, 35.0]
            .iter()
            .flat_map(|&y| xs.iter().map(move |&x| Vec2::new(x, y)))
            .collect();
        assert_eq!(f.gate(3).unwrap().pads, gate3);
    }

    /// Every obstacle, from the ref-6 §9.1 table as written.
    #[test]
    fn k9_all_eleven_obstacles_match_ref6() {
        use crate::geom::Circle;
        let rect = |x0, y0, x1, y1| {
            Shape::Polygon(
                Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1))
                    .to_polygon()
                    .unwrap(),
            )
        };
        let disc = |x, y, r| {
            Shape::Circle(Circle {
                centre: Vec2::new(x, y),
                radius: r,
            })
        };
        let tri = |p: [(f64, f64); 3]| Shape::Polygon(polygon(&p).unwrap());
        let want = [
            rect(620.0, 380.0, 780.0, 520.0),
            rect(360.0, 200.0, 390.0, 420.0),
            rect(1010.0, 480.0, 1040.0, 700.0),
            rect(560.0, 180.0, 700.0, 210.0),
            disc(450.0, 650.0, 60.0),
            disc(950.0, 250.0, 60.0),
            disc(700.0, 720.0, 45.0),
            disc(250.0, 300.0, 35.0),
            disc(1150.0, 600.0, 35.0),
            tri([(1100.0, 150.0), (1200.0, 170.0), (1130.0, 260.0)]),
            tri([(200.0, 700.0), (300.0, 730.0), (230.0, 810.0)]),
        ];
        let f = Field::crossroads();
        assert_eq!(f.obstacles.len(), want.len());
        for (i, (o, w)) in f.obstacles.iter().zip(want.iter()).enumerate() {
            assert_eq!(o.number, i as u32 + 1);
            assert_eq!(&o.shape, w, "obstacle {}", o.number);
        }
    }

    #[test]
    fn k3_nonsense_cell_grids_give_no_pads_instead_of_panicking() {
        let area = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(180.0, 120.0));
        for cell in [0.0, -30.0, f64::NAN, f64::INFINITY, 1e-9] {
            let g = Gate::with_cell_pads(1, area, Inward::PlusX, cell);
            assert!(g.pads.is_empty(), "cell {cell}");
        }
        let flat = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(180.0, 0.0));
        assert!(Gate::with_cell_pads(1, flat, Inward::PlusX, 30.0)
            .pads
            .is_empty());
    }

    #[test]
    fn crossroads_dimensions_and_counts() {
        let f = Field::crossroads();
        assert_eq!((f.width, f.height), (1400.0, 900.0));
        assert_eq!(f.gates.len(), 3);
        assert_eq!(f.obstacles.len(), 11);
        for g in &f.gates {
            assert_eq!(g.pads.len(), 24, "gate {}", g.number);
            assert_eq!((g.area.width(), g.area.height()), (180.0, 120.0));
            assert!(g.pads.iter().all(|p| g.area.contains(*p)));
        }
        assert_eq!(f.gate(1).unwrap().centre(), Vec2::new(120.0, 450.0));
        assert_eq!(f.gate(2).unwrap().centre(), Vec2::new(1280.0, 450.0));
        assert_eq!(f.gate(3).unwrap().centre(), Vec2::new(700.0, 80.0));
    }

    #[test]
    fn gate_1_pad_order_matches_ref6() {
        // Columns x = 195, 165 … 45; within a column, y = 405 … 495.
        let g = Field::crossroads().gate(1).unwrap().clone();
        assert_eq!(
            &g.pads[..5],
            &pts(&[
                (195.0, 405.0),
                (195.0, 435.0),
                (195.0, 465.0),
                (195.0, 495.0),
                (165.0, 405.0)
            ])[..]
        );
        assert_eq!(g.pads[23], Vec2::new(45.0, 495.0));
        assert_eq!(g.inward.heading(), 0.0);
    }

    #[test]
    fn gate_2_pad_order_matches_ref6() {
        // Columns x = 1205, 1235 … 1355; within a column, y = 405 … 495.
        let g = Field::crossroads().gate(2).unwrap().clone();
        assert_eq!(
            &g.pads[..5],
            &pts(&[
                (1205.0, 405.0),
                (1205.0, 435.0),
                (1205.0, 465.0),
                (1205.0, 495.0),
                (1235.0, 405.0)
            ])[..]
        );
        assert_eq!(g.pads[23], Vec2::new(1355.0, 495.0));
        assert_eq!(g.inward.heading(), PI);
    }

    #[test]
    fn gate_3_pad_order_matches_ref6() {
        // Rows y = 125, 95, 65, 35; within a row, x = 625 … 775.
        let g = Field::crossroads().gate(3).unwrap().clone();
        assert_eq!(
            &g.pads[..7],
            &pts(&[
                (625.0, 125.0),
                (655.0, 125.0),
                (685.0, 125.0),
                (715.0, 125.0),
                (745.0, 125.0),
                (775.0, 125.0),
                (625.0, 95.0)
            ])[..]
        );
        assert_eq!(g.pads[23], Vec2::new(775.0, 35.0));
        assert_eq!(g.inward.heading(), -FRAC_PI_2);
        // −π/2 points toward +y (ref-6 §9.1 "toward +y").
        assert!((Vec2::from_heading(g.inward.heading()).y - 1.0).abs() < 1e-12);
    }

    #[test]
    fn inward_vectors_agree_with_headings() {
        for i in [Inward::PlusX, Inward::MinusX, Inward::PlusY, Inward::MinusY] {
            let h = Vec2::from_heading(i.heading());
            assert!(h.dist(i.vector()) < 1e-12, "{i:?}");
        }
    }
}
