//! Field validity (ruleset §2, ref-4 §9.1).
//!
//! A field is valid when it is well formed and passes the four checks in
//! ref-4 §9.1:
//!
//! 1. every gate has a route to every other gate wide enough for an L
//!    chassis;
//! 2. no static obstacle overlaps a gate area, and gate areas do not
//!    overlap;
//! 3. no hostile shot can land in a gate area before deployment is over;
//! 4. the field diagonal is at least twice the longest lob range.
//!
//! [`check_field`] returns every violation, not the first. Closed launch
//! pads take no part in any of this (ref-4 §2.1).

use crate::catalogue::{Catalogue, ComponentId};
use crate::field::{Field, Gate};
use crate::geom::{Rect, Shape, Vec2};
use crate::unit::Rules;

/// Why a field is not valid.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldViolation {
    /// Well-formedness: a gate area is not wholly inside the field.
    GateOutsideField {
        /// Gate number.
        gate: u32,
    },
    /// Well-formedness: a gate has fewer pads than a full roster
    /// (ruleset §2: "enough reserved deployment positions for a full
    /// roster").
    TooFewPads {
        /// Gate number.
        gate: u32,
        /// Pads it has.
        pads: usize,
        /// Pads a full roster needs.
        needed: u32,
    },
    /// Well-formedness: a pad centre lies outside its gate area.
    PadOutsideGate {
        /// Gate number.
        gate: u32,
        /// The pad's position in deployment order.
        pad: usize,
    },
    /// Check 1: no route between two gates wide enough for the largest
    /// chassis.
    NoRoute {
        /// One gate.
        from: u32,
        /// The other.
        to: u32,
    },
    /// Check 2: a static obstacle overlaps a gate area.
    ObstacleInGate {
        /// Obstacle number.
        obstacle: u32,
        /// Gate number.
        gate: u32,
    },
    /// Check 2: two gate areas overlap.
    GatesOverlap {
        /// One gate.
        a: u32,
        /// The other.
        b: u32,
    },
    /// Check 3: a hostile shot from `from` can land in gate `to` on or
    /// before the last deployment tick.
    EarlyImpact {
        /// Attacking gate.
        from: u32,
        /// Target gate.
        to: u32,
        /// The weapon.
        weapon: ComponentId,
        /// Earliest impact tick.
        tick: u32,
        /// The last deployment tick it had to be later than.
        last_deployment: u32,
    },
    /// Check 4: the diagonal is shorter than twice the longest lob range.
    DiagonalTooShort {
        /// The diagonal, metres.
        diagonal: f64,
        /// Twice the longest lob range, metres.
        needed: f64,
    },
}

/// Runs every check and returns every violation. An empty list means the
/// field is valid under these rules.
pub fn check_field(field: &Field, rules: &Rules) -> Vec<FieldViolation> {
    let mut v = well_formed(field, rules);
    v.extend(check_routes(field, rules.catalogue.largest_radius()));
    v.extend(check_gate_overlaps(field));
    v.extend(
        earliest_impacts(field, rules)
            .into_iter()
            .filter(|b| !b.passes())
            .map(|b| FieldViolation::EarlyImpact {
                from: b.from,
                to: b.to,
                weapon: b.weapon,
                tick: b.impact_tick,
                last_deployment: b.last_deployment,
            }),
    );
    v.extend(check_diagonal(field, &rules.catalogue));
    v
}

fn well_formed(field: &Field, rules: &Rules) -> Vec<FieldViolation> {
    let mut v = Vec::new();
    let bounds = field.bounds();
    let needed = rules.params.max_roster_units;
    for g in &field.gates {
        if !bounds.contains_rect(&g.area) {
            v.push(FieldViolation::GateOutsideField { gate: g.number });
        }
        if g.pads.len() < needed as usize {
            v.push(FieldViolation::TooFewPads {
                gate: g.number,
                pads: g.pads.len(),
                needed,
            });
        }
        for (i, p) in g.pads.iter().enumerate() {
            if !g.area.contains(*p) {
                v.push(FieldViolation::PadOutsideGate {
                    gate: g.number,
                    pad: i,
                });
            }
        }
    }
    v
}

// ---------------------------------------------------------------- check 1

/// Grid spacing for the route search, metres. The search is **sound but not
/// complete**: every route it finds is a real one, because each step is
/// tested as a swept segment, but a corridor whose width is within about
/// one step of 24 m can be missed. **Ruleset gap:** ref-4 §9.1 check 1 says
/// "a route … wide enough for an L chassis (24 m)" and does not say where a
/// route starts and ends or how exactly it is measured; see
/// [`route_endpoint`].
pub const ROUTE_GRID_STEP: f64 = 1.0;

/// Where a gate's route starts and ends: the centre of its gate area, the
/// narrowest reading of "a route to every other gate". Gate areas hold no
/// obstacle (check 2), so the centre is clear for any chassis that fits in
/// the area.
pub fn route_endpoint(g: &Gate) -> Vec2 {
    g.centre()
}

/// Check 1: a disc of `radius` can travel between every pair of gate
/// endpoints without overlapping an obstacle or crossing the field edge.
/// Touching is allowed: a boundary is not overlap.
pub fn check_routes(field: &Field, radius: f64) -> Vec<FieldViolation> {
    let grid = ClearanceGrid::build(field, radius, ROUTE_GRID_STEP);
    let labels = grid.components();
    let label_of = |g: &Gate| grid.node_near(route_endpoint(g)).map(|i| labels[i]);
    let mut v = Vec::new();
    for (i, a) in field.gates.iter().enumerate() {
        for b in &field.gates[i + 1..] {
            let connected = matches!(
                (label_of(a), label_of(b)),
                (Some(la), Some(lb)) if la != 0 && la == lb
            );
            if !connected {
                v.push(FieldViolation::NoRoute {
                    from: a.number,
                    to: b.number,
                });
            }
        }
    }
    v
}

struct ClearanceGrid<'a> {
    field: &'a Field,
    radius: f64,
    step: f64,
    nx: usize,
    ny: usize,
    /// Clearance from each node to the nearest obstacle, capped.
    clearance: Vec<f64>,
}

impl<'a> ClearanceGrid<'a> {
    fn build(field: &'a Field, radius: f64, step: f64) -> Self {
        let nx = (field.width / step).floor() as usize + 1;
        let ny = (field.height / step).floor() as usize + 1;
        let cap = radius + step;
        let mut clearance = vec![cap; nx * ny];
        for o in &field.obstacles {
            let b = o.shape.bounds();
            let x0 = (((b.min.x - cap) / step).floor().max(0.0)) as usize;
            let y0 = (((b.min.y - cap) / step).floor().max(0.0)) as usize;
            let x1 = (((b.max.x + cap) / step).ceil() as usize).min(nx - 1);
            let y1 = (((b.max.y + cap) / step).ceil() as usize).min(ny - 1);
            for j in y0..=y1 {
                for i in x0..=x1 {
                    let p = Vec2::new(i as f64 * step, j as f64 * step);
                    let d = o.shape.dist_to_point(p);
                    let c = &mut clearance[j * nx + i];
                    if d < *c {
                        *c = d;
                    }
                }
            }
        }
        Self {
            field,
            radius,
            step,
            nx,
            ny,
            clearance,
        }
    }

    fn point(&self, i: usize) -> Vec2 {
        Vec2::new(
            (i % self.nx) as f64 * self.step,
            (i / self.nx) as f64 * self.step,
        )
    }

    fn free(&self, i: usize) -> bool {
        let p = self.point(i);
        let r = self.radius;
        p.x >= r
            && p.y >= r
            && p.x <= self.field.width - r
            && p.y <= self.field.height - r
            && self.clearance[i] >= r
    }

    /// A step between two free nodes is passable when the swept disc
    /// touches no obstacle. Clearance is 1-Lipschitz, so if both ends clear
    /// by half a step more than the radius the segment does too; otherwise
    /// test the segment exactly. The field edge is linear and needs no
    /// segment test.
    fn passable(&self, a: usize, b: usize) -> bool {
        let comfy = self.radius + self.step / 2.0;
        if self.clearance[a] >= comfy && self.clearance[b] >= comfy {
            return true;
        }
        let (pa, pb) = (self.point(a), self.point(b));
        self.field
            .obstacles
            .iter()
            .all(|o| o.shape.dist_to_segment(pa, pb) >= self.radius)
    }

    /// Connected-component labels over free nodes; 0 means blocked.
    fn components(&self) -> Vec<u32> {
        let n = self.nx * self.ny;
        let mut label = vec![0u32; n];
        let mut next = 0u32;
        let mut stack = Vec::new();
        for start in 0..n {
            if label[start] != 0 || !self.free(start) {
                continue;
            }
            next += 1;
            label[start] = next;
            stack.push(start);
            while let Some(i) = stack.pop() {
                let (x, y) = (i % self.nx, i / self.nx);
                let mut try_step = |j: usize| {
                    if label[j] == 0 && self.free(j) && self.passable(i, j) {
                        label[j] = next;
                        stack.push(j);
                    }
                };
                if x > 0 {
                    try_step(i - 1);
                }
                if x + 1 < self.nx {
                    try_step(i + 1);
                }
                if y > 0 {
                    try_step(i - self.nx);
                }
                if y + 1 < self.ny {
                    try_step(i + self.nx);
                }
            }
        }
        label
    }

    /// The grid node at a point, if the point is on the grid. A route
    /// endpoint off the grid is snapped to the nearest node and the snap is
    /// tested as a swept segment like any other step.
    fn node_near(&self, p: Vec2) -> Option<usize> {
        let i = (p.x / self.step).round();
        let j = (p.y / self.step).round();
        if i < 0.0 || j < 0.0 || i as usize >= self.nx || j as usize >= self.ny {
            return None;
        }
        let idx = j as usize * self.nx + i as usize;
        let node = self.point(idx);
        let clear = self
            .field
            .obstacles
            .iter()
            .all(|o| o.shape.dist_to_segment(p, node) >= self.radius);
        clear.then_some(idx)
    }
}

// ---------------------------------------------------------------- check 2

/// Whether two regions that only touch along a boundary "overlap" for check
/// 2. **Ruleset gap:** ref-4 §9.1 says "No static obstacle overlaps a gate
/// area, and gate areas do not overlap" without saying whether touching
/// counts. The narrowest reading is the ordinary meaning of overlap, a
/// shared region of positive area, so touching is allowed.
pub const TOUCHING_IS_OVERLAP: bool = false;

/// Check 2.
pub fn check_gate_overlaps(field: &Field) -> Vec<FieldViolation> {
    let mut v = Vec::new();
    for g in &field.gates {
        for o in &field.obstacles {
            if overlaps(&o.shape, &g.area) {
                v.push(FieldViolation::ObstacleInGate {
                    obstacle: o.number,
                    gate: g.number,
                });
            }
        }
    }
    for (i, a) in field.gates.iter().enumerate() {
        for b in &field.gates[i + 1..] {
            if a.area.overlaps_interior(&b.area) {
                v.push(FieldViolation::GatesOverlap {
                    a: a.number,
                    b: b.number,
                });
            }
        }
    }
    v
}

fn overlaps(shape: &Shape, r: &Rect) -> bool {
    if TOUCHING_IS_OVERLAP {
        shape.meets_rect(r)
    } else {
        shape.overlaps_rect_interior(r)
    }
}

// ---------------------------------------------------------------- check 3

/// The check-3 bound for one ordered pair of gates and one weapon.
#[derive(Clone, Debug, PartialEq)]
pub struct ImpactBound {
    /// Attacking gate.
    pub from: u32,
    /// Target gate.
    pub to: u32,
    /// The weapon.
    pub weapon: ComponentId,
    /// Shortest distance from any `from` pad to the `to` rectangle.
    pub pad_distance: f64,
    /// Effective reach: beam range plus the largest target radius, or lob
    /// maximum range plus maximum scatter plus blast radius.
    pub reach: f64,
    /// How far the attacker must travel: `max(0, pad_distance − reach)`.
    pub travel: f64,
    /// Movement steps needed to cover `travel`.
    pub steps: u32,
    /// The launch tick: a shot after `n` movement steps launches on tick
    /// `n − 1`, and never before tick 0.
    pub launch_tick: u32,
    /// The impact tick: the launch tick for a beam, plus flight for a lob.
    pub impact_tick: u32,
    /// The last deployment tick the impact must come after.
    pub last_deployment: u32,
}

impl ImpactBound {
    /// A strict pass: the impact is later than the last deployment tick.
    pub fn passes(&self) -> bool {
        self.impact_tick > self.last_deployment
    }
}

/// Distance the check-3 attacker covers in `n` movement steps: it starts at
/// rest, gains `accel` a step and is capped at `cap` (4 m/tick and 4/15 in
/// ref-4, giving `4n(n+1)/30` up to 15 steps and `4n − 28` after).
pub fn attacker_travel(n: u32, cap: f64, accel: f64) -> f64 {
    (1..=n).map(|k| cap.min(accel * f64::from(k))).sum()
}

/// The fewest movement steps that cover `distance`.
fn steps_to_cover(distance: f64, cap: f64, accel: f64) -> u32 {
    // A tolerance well below a millimetre, so a figure that lands exactly on
    // a step boundary in decimal is not pushed a step later by binary
    // rounding.
    const TOLERANCE: f64 = 1e-9;
    let mut n = 0;
    let mut covered = 0.0;
    while covered < distance - TOLERANCE {
        n += 1;
        covered += cap.min(accel * f64::from(n));
    }
    n
}

/// Check 3's bound for every ordered pair of gates and every catalogue
/// emitter, in gate order then catalogue order.
pub fn earliest_impacts(field: &Field, rules: &Rules) -> Vec<ImpactBound> {
    let cat = &rules.catalogue;
    let cap = rules.movement.speed_cap;
    let accel = rules.movement.max_acceleration();
    let last_deployment = rules.params.last_deployment_tick();
    let target_radius = cat.largest_radius();

    // (weapon, reach, flight)
    let mut weapons: Vec<(ComponentId, f64, u32)> = Vec::new();
    for (id, b) in cat.beams() {
        weapons.push((id, b.range + target_radius, 0));
    }
    for (id, l) in cat.lobs() {
        let scatter = LOB_SCATTER_FRACTION * l.max_range;
        weapons.push((id, l.max_range + scatter + l.blast_radius, l.flight));
    }

    let mut out = Vec::new();
    for src in &field.gates {
        for dst in &field.gates {
            if src.number == dst.number {
                continue;
            }
            let pad_distance = src
                .pads
                .iter()
                .map(|p| dst.area.dist_to_point(*p))
                .fold(f64::INFINITY, f64::min);
            for &(weapon, reach, flight) in &weapons {
                let travel = (pad_distance - reach).max(0.0);
                let steps = steps_to_cover(travel, cap, accel);
                let launch_tick = steps.max(1) - 1;
                out.push(ImpactBound {
                    from: src.number,
                    to: dst.number,
                    weapon,
                    pad_distance,
                    reach,
                    travel,
                    steps,
                    launch_tick,
                    impact_tick: launch_tick + flight,
                    last_deployment,
                });
            }
        }
    }
    out
}

/// Maximum lob scatter as a fraction of launch distance (ref-4 §4.6:
/// `ρ = 0.03 × launch_distance × sqrt(u)`, at most `0.03 × distance`).
pub const LOB_SCATTER_FRACTION: f64 = 0.03;

// ---------------------------------------------------------------- check 4

/// Check 4: the diagonal is at least twice the longest lob range.
pub fn check_diagonal(field: &Field, cat: &Catalogue) -> Vec<FieldViolation> {
    let needed = 2.0 * cat.longest_lob_range();
    let diagonal = field.diagonal();
    if diagonal >= needed {
        Vec::new()
    } else {
        vec![FieldViolation::DiagonalTooShort { diagonal, needed }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Inward, Obstacle};
    use crate::geom::Circle;

    fn rules() -> Rules {
        Rules::ref4()
    }

    fn r1(x: f64) -> f64 {
        (x * 10.0).round() / 10.0
    }

    fn wall(n: u32, x0: f64, y0: f64, x1: f64, y1: f64) -> Obstacle {
        Obstacle {
            number: n,
            shape: Shape::Polygon(
                Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1))
                    .to_polygon()
                    .unwrap(),
            ),
        }
    }

    #[test]
    fn crossroads_passes_all_four_checks() {
        assert_eq!(check_field(&Field::crossroads(), &rules()), vec![]);
    }

    #[test]
    fn crossroads_figures_match_ref4() {
        let f = Field::crossroads();
        let g = |n| f.gate(n).unwrap().centre();
        assert_eq!(g(1).dist(g(2)).round(), 1160.0);
        assert_eq!(g(1).dist(g(3)).round(), 688.0);
        assert_eq!(g(2).dist(g(3)).round(), 688.0);
        assert_eq!(f.diagonal().round(), 1664.0);
        let bounds = earliest_impacts(&f, &rules());
        let nearest = bounds
            .iter()
            .map(|b| b.pad_distance)
            .fold(f64::INFINITY, f64::min);
        assert_eq!(r1(nearest), 492.4);
        for (from, to) in [(1, 3), (2, 3), (3, 1), (3, 2)] {
            let b = bounds
                .iter()
                .find(|b| b.from == from && b.to == to)
                .unwrap();
            assert_eq!(r1(b.pad_distance), 492.4, "{from}->{to}");
        }
    }

    #[test]
    fn attacker_travel_matches_the_closed_form() {
        let (cap, accel) = (4.0, 4.0 / 15.0);
        for n in 0..=15u32 {
            let closed = 4.0 * f64::from(n) * f64::from(n + 1) / 30.0;
            assert!(
                (attacker_travel(n, cap, accel) - closed).abs() < 1e-9,
                "n={n}"
            );
        }
        for n in 16..=120u32 {
            let closed = 4.0 * f64::from(n) - 28.0;
            assert!(
                (attacker_travel(n, cap, accel) - closed).abs() < 1e-9,
                "n={n}"
            );
        }
    }

    /// ref-4 §9.1's table, on the nearest pair of gates: weapon, effective
    /// reach, distance to travel, launch tick, earliest impact tick.
    #[test]
    fn earliest_impact_table_is_reproduced() {
        use ComponentId::*;
        let table = [
            (B1, 162.0, 330.4, 89, 89),
            (B2, 232.0, 260.4, 72, 72),
            (B3, 312.0, 180.4, 52, 52),
            (L1, 432.0, 60.4, 22, 62),
            (L2, 646.0, 0.0, 0, 60),
        ];
        let bounds = earliest_impacts(&Field::crossroads(), &rules());
        for (from, to) in [(1, 3), (2, 3), (3, 1), (3, 2)] {
            for (weapon, reach, travel, launch, impact) in table {
                let b = bounds
                    .iter()
                    .find(|b| b.from == from && b.to == to && b.weapon == weapon)
                    .unwrap();
                assert_eq!(r1(b.reach), reach, "{weapon:?} reach");
                assert_eq!(r1(b.travel), travel, "{weapon:?} travel");
                assert_eq!(b.launch_tick, launch, "{weapon:?} launch");
                assert_eq!(b.impact_tick, impact, "{weapon:?} impact");
                assert!(b.passes());
            }
        }
        // "The earliest is tick 52, six ticks after the last deployment."
        let earliest = bounds.iter().map(|b| b.impact_tick).min().unwrap();
        assert_eq!(earliest, 52);
        assert_eq!(rules().params.last_deployment_tick(), 46);
    }

    // A plain two-gate field that passes everything, for the failure tests.
    fn open_field() -> Field {
        Field {
            name: "open".into(),
            width: 1400.0,
            height: 900.0,
            gates: vec![
                crate::field::Gate::with_cell_pads(
                    1,
                    Rect::from_corners(Vec2::new(30.0, 390.0), Vec2::new(210.0, 510.0)),
                    Inward::PlusX,
                    30.0,
                ),
                crate::field::Gate::with_cell_pads(
                    2,
                    Rect::from_corners(Vec2::new(1190.0, 390.0), Vec2::new(1370.0, 510.0)),
                    Inward::MinusX,
                    30.0,
                ),
            ],
            obstacles: vec![],
        }
    }

    #[test]
    fn the_open_field_is_valid() {
        assert_eq!(check_field(&open_field(), &rules()), vec![]);
    }

    #[test]
    fn check_1_rejects_a_field_cut_in_two() {
        let mut f = open_field();
        f.obstacles.push(wall(1, 690.0, 0.0, 710.0, 900.0));
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::NoRoute { from: 1, to: 2 }]
        );
    }

    #[test]
    fn check_1_measures_the_width_of_a_gap() {
        // A wall with a gap at the top: 20 m is too narrow for 24 m; 30 m
        // is wide enough.
        let narrow = {
            let mut f = open_field();
            f.obstacles.push(wall(1, 690.0, 20.0, 710.0, 900.0));
            f
        };
        assert_eq!(
            check_routes(&narrow, 12.0),
            vec![FieldViolation::NoRoute { from: 1, to: 2 }]
        );
        let wide = {
            let mut f = open_field();
            f.obstacles.push(wall(1, 690.0, 30.0, 710.0, 900.0));
            f
        };
        assert_eq!(check_routes(&wide, 12.0), vec![]);
        // A gap between two discs of radius 40, closed above and below by
        // walls that end inside the discs: 26 m passes, 22 m does not.
        let between = |gap: f64| {
            let mut f = open_field();
            let top = 450.0 - gap / 2.0 - 40.0;
            let bottom = 450.0 + gap / 2.0 + 40.0;
            f.obstacles.push(wall(1, 690.0, 0.0, 710.0, top));
            f.obstacles.push(wall(2, 690.0, bottom, 710.0, 900.0));
            for (n, y) in [(3, top), (4, bottom)] {
                f.obstacles.push(Obstacle {
                    number: n,
                    shape: Shape::Circle(Circle {
                        centre: Vec2::new(700.0, y),
                        radius: 40.0,
                    }),
                });
            }
            f
        };
        assert_eq!(check_routes(&between(26.0), 12.0), vec![]);
        assert_eq!(
            check_routes(&between(22.0), 12.0),
            vec![FieldViolation::NoRoute { from: 1, to: 2 }]
        );
    }

    #[test]
    fn check_2_rejects_an_obstacle_in_a_gate_and_overlapping_gates() {
        let mut f = open_field();
        f.obstacles.push(Obstacle {
            number: 9,
            shape: Shape::Circle(Circle {
                centre: Vec2::new(220.0, 450.0),
                radius: 15.0,
            }),
        });
        assert_eq!(
            check_gate_overlaps(&f),
            vec![FieldViolation::ObstacleInGate {
                obstacle: 9,
                gate: 1
            }]
        );
        // Touching only is not overlap (TOUCHING_IS_OVERLAP = false).
        f.obstacles[0].shape = Shape::Circle(Circle {
            centre: Vec2::new(225.0, 450.0),
            radius: 15.0,
        });
        assert_eq!(check_gate_overlaps(&f), vec![]);

        let mut g = open_field();
        g.gates[1] = crate::field::Gate::with_cell_pads(
            2,
            Rect::from_corners(Vec2::new(200.0, 400.0), Vec2::new(380.0, 520.0)),
            Inward::MinusX,
            30.0,
        );
        assert!(check_field(&g, &rules()).contains(&FieldViolation::GatesOverlap { a: 1, b: 2 }));
    }

    #[test]
    fn check_3_rejects_gates_that_are_too_close() {
        // Gate 2 moved to 250 m from gate 1's nearest pad: a B3 needs no
        // travel at all and fires on tick 0.
        let mut f = open_field();
        f.gates[1] = crate::field::Gate::with_cell_pads(
            2,
            Rect::from_corners(Vec2::new(445.0, 390.0), Vec2::new(625.0, 510.0)),
            Inward::MinusX,
            30.0,
        );
        let v = check_field(&f, &rules());
        assert!(v.contains(&FieldViolation::EarlyImpact {
            from: 1,
            to: 2,
            weapon: ComponentId::B3,
            tick: 0,
            last_deployment: 46,
        }));
        assert!(v
            .iter()
            .all(|x| matches!(x, FieldViolation::EarlyImpact { .. })));
    }

    #[test]
    fn check_3_is_strict() {
        // Place gate 2 so the fastest B3 impact is exactly tick 46: travel
        // for 47 steps is 4 × 47 − 28 = 160 m, plus 312 m reach.
        let mut f = open_field();
        let x0 = 195.0 + 160.0 + 312.0;
        f.gates[1] = crate::field::Gate::with_cell_pads(
            2,
            Rect::from_corners(Vec2::new(x0, 390.0), Vec2::new(x0 + 180.0, 510.0)),
            Inward::MinusX,
            30.0,
        );
        let b3 = earliest_impacts(&f, &rules())
            .into_iter()
            .find(|b| b.from == 1 && b.to == 2 && b.weapon == ComponentId::B3)
            .unwrap();
        assert_eq!(b3.impact_tick, 46);
        assert!(!b3.passes());
    }

    #[test]
    fn check_4_rejects_a_small_field() {
        let mut f = open_field();
        f.width = 800.0;
        f.height = 600.0;
        f.gates[1] = crate::field::Gate::with_cell_pads(
            2,
            Rect::from_corners(Vec2::new(590.0, 390.0), Vec2::new(770.0, 510.0)),
            Inward::MinusX,
            30.0,
        );
        assert_eq!(
            check_diagonal(&f, &rules().catalogue),
            vec![FieldViolation::DiagonalTooShort {
                diagonal: 1000.0,
                needed: 1200.0
            }]
        );
    }

    #[test]
    fn malformed_gates_are_rejected() {
        let mut f = open_field();
        f.gates[0].pads.truncate(20);
        f.gates[1].area = Rect::from_corners(Vec2::new(1300.0, 390.0), Vec2::new(1480.0, 510.0));
        let v = check_field(&f, &rules());
        assert!(v.contains(&FieldViolation::TooFewPads {
            gate: 1,
            pads: 20,
            needed: 24
        }));
        assert!(v.contains(&FieldViolation::GateOutsideField { gate: 2 }));
        assert!(v
            .iter()
            .any(|x| matches!(x, FieldViolation::PadOutsideGate { gate: 2, .. })));
    }

    #[test]
    fn gate_order_does_not_change_the_verdict() {
        // Fairness: listing the gates in another order finds the same
        // violations, up to the order they are reported in.
        let mut f = open_field();
        f.obstacles.push(wall(1, 690.0, 0.0, 710.0, 900.0));
        let mut g = f.clone();
        g.gates.reverse();
        let norm = |v: Vec<FieldViolation>| {
            let mut s: Vec<String> = v
                .into_iter()
                .map(|x| match x {
                    FieldViolation::NoRoute { from, to } => {
                        format!("NoRoute {}-{}", from.min(to), from.max(to))
                    }
                    other => format!("{other:?}"),
                })
                .collect();
            s.sort();
            s
        };
        assert_eq!(
            norm(check_field(&f, &rules())),
            norm(check_field(&g, &rules()))
        );
    }
}
