//! The navigation grid (§5): nodes, neighbours, and which nodes are free
//! and which neighbours joined.

use crate::constants::{CLEARANCE, GRID};
use crate::world::{passes, Blocker, World};
use crate::Node;
use krobots_api::geom::Vec2;
use krobots_api::maths;

/// The neighbour directions in the tie order of §6: "N, NE, E, SE, S, SW,
/// W, NW (N is the lower row)", as `(row, column)` steps.
pub(crate) const DIRS: [(i64, i64); 8] = [
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
];

/// The direction opposite `d`.
fn opposite(d: usize) -> usize {
    (d + 4) % 8
}

/// An edge's integer cost (§5): straight 10, diagonal 14.
pub(crate) fn edge_cost(d: usize) -> u32 {
    if d.is_multiple_of(2) {
        10
    } else {
        14
    }
}

/// The grid over one field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grid {
    pub columns: usize,
    pub rows: usize,
}

impl Grid {
    /// §5.1: "Nodes are the points `(G/2 + i·G, G/2 + j·G)` for integers
    /// `i, j ≥ 0` that lie inside the field."
    pub(crate) fn new(width: f64, height: f64) -> Self {
        let count = |extent: f64| {
            let mut n = 0usize;
            while GRID / 2.0 + n as f64 * GRID <= extent {
                n += 1;
            }
            n
        };
        Self {
            columns: count(width),
            rows: count(height),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.columns * self.rows
    }

    /// Node indices run in node order: lowest row, then lowest column.
    pub(crate) fn node(&self, i: usize) -> Node {
        Node {
            row: (i / self.columns) as u32,
            column: (i % self.columns) as u32,
        }
    }

    pub(crate) fn point(&self, i: usize) -> Vec2 {
        let n = self.node(i);
        Vec2::new(
            GRID / 2.0 + f64::from(n.column) * GRID,
            GRID / 2.0 + f64::from(n.row) * GRID,
        )
    }

    /// The index step to the neighbour in direction `d`.
    pub(crate) fn offset(&self, d: usize) -> isize {
        let (dr, dc) = DIRS[d];
        dr as isize * self.columns as isize + dc as isize
    }

    /// The neighbour of `i` in direction `d`, if it is a node.
    pub(crate) fn neighbour(&self, i: usize, d: usize) -> Option<usize> {
        let (dr, dc) = DIRS[d];
        let row = (i / self.columns) as i64 + dr;
        let column = (i % self.columns) as i64 + dc;
        (row >= 0 && column >= 0 && (row as usize) < self.rows && (column as usize) < self.columns)
            .then(|| row as usize * self.columns + column as usize)
    }

    /// The node indices whose rows and columns could lie in `[lo, hi]`,
    /// widened by one node either way.
    pub(crate) fn span(&self, lo: Vec2, hi: Vec2) -> (usize, usize, usize, usize) {
        let first = |v: f64, n: usize| {
            maths::clamp(((v - GRID / 2.0) / GRID).floor() - 1.0, 0.0, n as f64 - 1.0) as usize
        };
        let last = |v: f64, n: usize| {
            maths::clamp(((v - GRID / 2.0) / GRID).ceil() + 1.0, 0.0, n as f64 - 1.0) as usize
        };
        (
            first(lo.y, self.rows),
            last(hi.y, self.rows),
            first(lo.x, self.columns),
            last(hi.x, self.columns),
        )
    }
}

/// Which nodes are free and which neighbours joined (§5.2, §5.3), against
/// some set of blockers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layer {
    pub free: Vec<bool>,
    /// Bit `d` set: joined to the neighbour in direction `d`.
    pub joined: Vec<u8>,
}

impl Layer {
    pub(crate) fn joined(&self, i: usize, d: usize) -> bool {
        self.joined[i] & (1 << d) != 0
    }

    /// The layer against the field edge alone.
    pub(crate) fn open(grid: &Grid, world: &World, rho: f64) -> Self {
        let free: Vec<bool> = (0..grid.len())
            .map(|i| passes(world.edge_dist_to_point(grid.point(i)), rho))
            .collect();
        let mut joined = vec![0u8; grid.len()];
        for (i, bits) in joined.iter_mut().enumerate() {
            for d in 0..8 {
                if let Some(j) = grid.neighbour(i, d) {
                    // The field is convex: a segment's distance to its
                    // outside is the lesser of its ends'.
                    if passes(
                        world.edge_dist_to_segment(grid.point(i), grid.point(j)),
                        rho,
                    ) {
                        *bits |= 1 << d;
                    }
                }
            }
        }
        Self { free, joined }
    }

    /// Applies `blockers`: every node and edge near one is tested against
    /// it, and those far from it are clear of it by construction.
    pub(crate) fn apply(&mut self, grid: &Grid, blockers: &[Blocker], rho: f64) {
        for b in blockers {
            let Some(bounds) = b.bounds else { continue };
            let lo = Vec2::new(bounds.min.x - rho - GRID, bounds.min.y - rho - GRID);
            let hi = Vec2::new(bounds.max.x + rho + GRID, bounds.max.y + rho + GRID);
            let (r0, r1, c0, c1) = grid.span(lo, hi);
            for row in r0..=r1 {
                for column in c0..=c1 {
                    let i = row * grid.columns + column;
                    let p = grid.point(i);
                    if self.free[i] && !b.far_from(p, p, rho) && !passes(b.dist_to_point(p), rho) {
                        self.free[i] = false;
                    }
                    // Each undirected edge once, from its end with the
                    // forward directions E, SE, S, SW.
                    for d in 2..6 {
                        if self.joined[i] & (1 << d) == 0 {
                            continue;
                        }
                        let Some(j) = grid.neighbour(i, d) else {
                            continue;
                        };
                        let q = grid.point(j);
                        let elo = Vec2::new(maths::min(p.x, q.x), maths::min(p.y, q.y));
                        let ehi = Vec2::new(maths::max(p.x, q.x), maths::max(p.y, q.y));
                        if !b.far_from(elo, ehi, rho) && !passes(b.dist_to_segment(p, q), rho) {
                            self.joined[i] &= !(1 << d);
                            self.joined[j] &= !(1 << opposite(d));
                        }
                    }
                }
            }
        }
    }

    /// §5.3: "Two free nodes [...] are joined when the segment between
    /// them is clear": an edge to a node that is not free is not joined.
    pub(crate) fn settle(&mut self, grid: &Grid) {
        for i in 0..grid.len() {
            for d in 0..8 {
                if let Some(j) = grid.neighbour(i, d) {
                    if !(self.free[i] && self.free[j]) {
                        self.joined[i] &= !(1 << d);
                    }
                }
            }
        }
    }

    /// The layer against every blocker of `world`, built from scratch.
    pub(crate) fn build(grid: &Grid, world: &World, r: f64) -> Self {
        let rho = r + CLEARANCE;
        let mut layer = Self::open(grid, world, rho);
        layer.apply(grid, &world.blockers, rho);
        layer.settle(grid);
        layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossroads_has_140_by_90_nodes_in_node_order() {
        let g = Grid::new(1400.0, 900.0);
        assert_eq!((g.columns, g.rows), (140, 90));
        assert_eq!(g.point(0), Vec2::new(5.0, 5.0));
        assert_eq!(g.point(141), Vec2::new(15.0, 15.0));
        assert_eq!(g.node(141), Node { row: 1, column: 1 });
        // N is the lower row.
        assert_eq!(g.neighbour(141, 0), Some(1));
        assert_eq!(g.neighbour(0, 0), None);
        assert_eq!(g.neighbour(0, 3), Some(141));
    }

    /// The pruned layer equals the brute-force one: every node and every
    /// edge tested against every blocker.
    #[test]
    fn the_pruned_layer_is_the_brute_force_layer() {
        use crate::world::Blocker;
        use krobots_api::geom::Circle;
        use krobots_api::sensing::BlockShape;
        let grid = Grid::new(200.0, 150.0);
        let blockers = vec![
            Blocker::disc(Circle {
                centre: Vec2::new(50.0, 50.0),
                radius: 12.0,
            }),
            Blocker::disc(Circle {
                centre: Vec2::new(101.0, 95.0),
                radius: 3.0,
            }),
            crate::world::tests::region(
                (2, 1),
                &BlockShape::Polygon(vec![
                    Vec2::new(80.0, 40.0),
                    Vec2::new(120.0, 40.0),
                    Vec2::new(80.0, 80.0),
                ]),
            ),
        ];
        let world = crate::world::tests::world(200.0, 150.0, blockers);
        let r = 3.0;
        let rho = r + CLEARANCE;
        let layer = Layer::build(&grid, &world, r);
        // No pruning at all: the edge and every blocker.
        let point = |p: Vec2| {
            passes(world.edge_dist_to_point(p), rho)
                && world
                    .blockers
                    .iter()
                    .all(|b| passes(b.dist_to_point(p), rho))
        };
        let segment = |p: Vec2, q: Vec2| {
            passes(world.edge_dist_to_segment(p, q), rho)
                && world
                    .blockers
                    .iter()
                    .all(|b| passes(b.dist_to_segment(p, q), rho))
        };
        let mut blocked = 0;
        for i in 0..grid.len() {
            let p = grid.point(i);
            assert_eq!(layer.free[i], point(p), "{p:?}");
            blocked += usize::from(!point(p));
            for d in 0..8 {
                let want = grid
                    .neighbour(i, d)
                    .is_some_and(|j| point(p) && point(grid.point(j)) && segment(p, grid.point(j)));
                assert_eq!(layer.joined(i, d), want, "{p:?} {d}");
            }
        }
        assert!(blocked > 50, "the fixture blocks something: {blocked}");
    }
}
