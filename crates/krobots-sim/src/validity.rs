//! Field validity (ruleset §2, ref-6 §9.1).
//!
//! A field is valid when the rules data is sound, the field is well formed
//! (ref-6 §9.1, the paragraph before the checks) and it passes the four
//! checks:
//!
//! 1. every deployment pad of every gate is connected to every pad of every
//!    other gate for a disc of the largest legal chassis radius;
//! 2. no static obstacle overlaps a gate area, and no two gate areas
//!    overlap;
//! 3. no hostile shot can land in a gate area before deployment is over;
//! 4. the field diagonal is at least twice the longest lob range.
//!
//! [`check_field`] reports every violation it can determine. It does not
//! run a calculation whose inputs are already known to be bad: problems in
//! the rules data stop everything, and a field that is not well formed is
//! not put through the four checks (K3, sprint 001 checkpoint 1). Closed
//! launch pads take no part in any of this (ref-6 §2.1).

use crate::beam::BEAM_EPSILON;
use crate::catalogue::{Catalogue, ComponentId};
use crate::field::{order_pads, Field, Gate};
use crate::geom::{polygons_overlap_interior, Shape, Vec2};
use crate::lob::LOB_EPSILON;
use crate::unit::{Rules, RulesProblem};
use krobots_api::maths;

/// Why a field is not valid.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldViolation {
    /// The rules data the field is checked against is itself unsound.
    Rules(RulesProblem),
    /// Well-formedness: the field's size is not finite and positive.
    BadDimensions {
        /// Width.
        width: f64,
        /// Height.
        height: f64,
    },
    /// Well-formedness: fewer than two gates.
    TooFewGates {
        /// Gates on the field.
        count: usize,
    },
    /// Well-formedness: two gates share a number.
    DuplicateGateNumber {
        /// The number.
        number: u32,
    },
    /// Well-formedness: two static obstacles share a number.
    DuplicateObstacleNumber {
        /// The number.
        number: u32,
    },
    /// Well-formedness: a gate area has a non-finite coordinate or no area.
    BadGateArea {
        /// Gate number.
        gate: u32,
    },
    /// Well-formedness: a gate area is not wholly inside the field.
    GateOutsideField {
        /// Gate number.
        gate: u32,
    },
    /// Well-formedness: a circle obstacle has a non-finite centre or a
    /// radius that is not finite and positive. (Polygons are refused at
    /// construction.)
    BadObstacle {
        /// Obstacle number.
        obstacle: u32,
    },
    /// Well-formedness: a static obstacle is not wholly inside the field.
    ObstacleOutsideField {
        /// Obstacle number.
        obstacle: u32,
    },
    /// Well-formedness: two static obstacles overlap in positive area
    /// (ref-7 §9.1 [council], sprint 001 checkpoint 3). Touching is allowed.
    ObstaclesOverlap {
        /// One obstacle's number.
        a: u32,
        /// The other's.
        b: u32,
    },
    /// Well-formedness: a gate does not have exactly one pad per roster
    /// place.
    WrongPadCount {
        /// Gate number.
        gate: u32,
        /// Pads it has.
        pads: usize,
        /// Pads it must have.
        needed: u32,
    },
    /// Well-formedness: a pad is not finite, or its full launch-pad disc
    /// does not lie inside its gate.
    BadPad {
        /// Gate number.
        gate: u32,
        /// The pad's position in deployment order.
        pad: usize,
    },
    /// Well-formedness: two launch-pad discs of one gate overlap
    /// (coincident pads included).
    PadsOverlap {
        /// Gate number.
        gate: u32,
        /// One pad's position in deployment order.
        a: usize,
        /// The other's.
        b: usize,
    },
    /// Well-formedness: the pads are not in the deployment order ref-6
    /// §9.1 prescribes.
    PadsOutOfOrder {
        /// Gate number.
        gate: u32,
    },
    /// Check 1: a pad has no clear swept path to its gate's centre for the
    /// largest chassis.
    PadNotConnected {
        /// Gate number.
        gate: u32,
        /// The pad's position in deployment order.
        pad: usize,
    },
    /// Check 1: the validator's grid search could not certify a route
    /// between two gate centres for the largest chassis. This is the V0
    /// authoring restriction in ref-6 §9.1, not a proof that no route
    /// exists: a geometrically possible route too narrow or poorly aligned
    /// for the 1 m grid is not certified.
    RouteNotCertified {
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

/// Checks a field against a set of rules and returns every violation. An
/// empty list means the field is valid under these rules.
pub fn check_field(field: &Field, rules: &Rules) -> Vec<FieldViolation> {
    let problems = rules.check();
    if !problems.is_empty() {
        return problems.into_iter().map(FieldViolation::Rules).collect();
    }
    let wf = well_formed(field, rules);
    if !wf.is_empty() {
        return wf;
    }
    let mut v = check_routes(field, rules.reachability_radius());
    v.extend(check_gate_overlaps(field));
    v.extend(
        impact_bounds(field, rules)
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

// --------------------------------------------------------- well-formedness

/// ref-6 §9.1 [council], before the four checks: "The field has finite,
/// positive dimensions. Every gate rectangle and static obstacle lies
/// wholly inside the field, including its boundary. Contact with the field
/// edge is allowed. Every gate has a unique number and 24 distinct
/// deployment pads in deployment order. Each pad's full 12 m radius disc
/// lies inside its gate, and pad interiors do not overlap. Static obstacle
/// numbers are unique. All coordinates are finite, circles have positive
/// radius, and polygons are simple, convex and of positive area."
/// ref-7 adds [council]: "No two static obstacles overlap in positive
/// area."
///
/// The pad count and radius come from the rules (`max_roster_units`,
/// `launch_pad_radius`), so an alternative configuration stays consistent.
pub fn well_formed(field: &Field, rules: &Rules) -> Vec<FieldViolation> {
    let mut v = Vec::new();
    let (w, h) = (field.width, field.height);
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        // Nothing else can be placed against bounds that do not exist.
        return vec![FieldViolation::BadDimensions {
            width: w,
            height: h,
        }];
    }
    if field.gates.len() < 2 {
        v.push(FieldViolation::TooFewGates {
            count: field.gates.len(),
        });
    }
    for number in duplicates(field.gates.iter().map(|g| g.number)) {
        v.push(FieldViolation::DuplicateGateNumber { number });
    }
    for number in duplicates(field.obstacles.iter().map(|o| o.number)) {
        v.push(FieldViolation::DuplicateObstacleNumber { number });
    }
    let bounds = field.bounds();
    let needed = rules.params.max_roster_units;
    let r = rules.params.launch_pad_radius;
    for g in &field.gates {
        if !g.area.is_proper() {
            v.push(FieldViolation::BadGateArea { gate: g.number });
            continue;
        }
        if !bounds.contains_rect(&g.area) {
            v.push(FieldViolation::GateOutsideField { gate: g.number });
        }
        if g.pads.len() != needed as usize {
            v.push(FieldViolation::WrongPadCount {
                gate: g.number,
                pads: g.pads.len(),
                needed,
            });
        }
        let mut pads_ok = true;
        for (i, p) in g.pads.iter().enumerate() {
            let disc_inside = p.x.is_finite()
                && p.y.is_finite()
                && p.x - r >= g.area.min.x
                && p.x + r <= g.area.max.x
                && p.y - r >= g.area.min.y
                && p.y + r <= g.area.max.y;
            if !disc_inside {
                v.push(FieldViolation::BadPad {
                    gate: g.number,
                    pad: i,
                });
                pads_ok = false;
            }
        }
        if !pads_ok {
            continue;
        }
        for i in 0..g.pads.len() {
            for j in i + 1..g.pads.len() {
                if g.pads[i].dist(g.pads[j]) < 2.0 * r {
                    v.push(FieldViolation::PadsOverlap {
                        gate: g.number,
                        a: i,
                        b: j,
                    });
                }
            }
        }
        let mut ordered = g.pads.clone();
        order_pads(&mut ordered, g.inward);
        if ordered != g.pads {
            v.push(FieldViolation::PadsOutOfOrder { gate: g.number });
        }
    }
    for o in &field.obstacles {
        if let Shape::Circle(c) = &o.shape {
            let ok = c.centre.x.is_finite()
                && c.centre.y.is_finite()
                && c.radius.is_finite()
                && c.radius > 0.0;
            if !ok {
                v.push(FieldViolation::BadObstacle { obstacle: o.number });
                continue;
            }
        }
        if !bounds.contains_rect(&o.shape.bounds()) {
            v.push(FieldViolation::ObstacleOutsideField { obstacle: o.number });
        }
    }
    let obs = &field.obstacles;
    for i in 0..obs.len() {
        for j in i + 1..obs.len() {
            if shapes_overlap_interior(&obs[i].shape, &obs[j].shape) {
                v.push(FieldViolation::ObstaclesOverlap {
                    a: obs[i].number,
                    b: obs[j].number,
                });
            }
        }
    }
    v
}

/// Whether two obstacle shapes share interior points (positive area).
/// Shapes that only touch do not.
fn shapes_overlap_interior(a: &Shape, b: &Shape) -> bool {
    match (a, b) {
        (Shape::Polygon(p), Shape::Polygon(q)) => polygons_overlap_interior(p, q),
        (Shape::Circle(c), Shape::Circle(d)) => c.centre.dist(d.centre) < c.radius + d.radius,
        (Shape::Circle(c), Shape::Polygon(p)) | (Shape::Polygon(p), Shape::Circle(c)) => {
            p.contains(c.centre) || p.dist_to_point(c.centre) < c.radius
        }
    }
}

/// Values that occur more than once, each reported once, ascending.
fn duplicates(values: impl Iterator<Item = u32>) -> Vec<u32> {
    let mut all: Vec<u32> = values.collect();
    all.sort_unstable();
    let mut out = Vec::new();
    for w in all.windows(2) {
        if w[0] == w[1] && out.last() != Some(&w[0]) {
            out.push(w[0]);
        }
    }
    out
}

// ---------------------------------------------------------------- check 1

/// Grid spacing for the route search, metres. ref-6 §9.1 check 1 [council]:
/// "For V0, a field must demonstrate this connectivity using the
/// validator's 1 m grid and swept-segment checks." The search is sound
/// (every route it finds is real, because each step is tested as a swept
/// segment) and conservative (a corridor within about a metre of the
/// chassis width, or poorly aligned to the grid, may not be certified).
pub const ROUTE_GRID_STEP: f64 = 1.0;

/// How far a route's test disc may come short of its radius and still count
/// as clear, metres. ref-8 §9.1 check 1 [council]: "For V0 route
/// certification, a clearance shortfall of at most `1e-9 m` is treated as
/// tangential contact." The ref-8 test disc (13.2 m) is not a binary
/// fraction, so a corridor exactly 26.4 m wide would otherwise fail by an
/// ulp. The same order as movement's `CONTACT_EPSILON`.
pub const ROUTE_TOLERANCE: f64 = 1e-9;

/// The most grid nodes the route search will allocate. A larger field is
/// reported as uncertified rather than exhausting memory.
pub const ROUTE_GRID_MAX_NODES: usize = 50_000_000;

/// Check 1, ref-8 §9.1 [agreed]: "With units and temporary launch pads
/// absent, a test disc must be able to travel from every deployment pad of
/// every gate to every deployment pad of every other gate without
/// penetrating a static obstacle or crossing the field boundary. Tangential
/// contact is allowed. A gate centre may represent all its pads when each
/// pad has a clear swept path to that centre." ref-8 [Ken]: "The test
/// disc's radius is `1.10 × the largest legal chassis radius`, currently
/// 13.2 m. Every reachability check uses this radius, including each swept
/// path from a pad to its gate centre." [`check_field`] passes
/// [`Rules::reachability_radius`]; this function takes the radius so tests
/// can probe it directly.
///
/// So: every pad must have a clear straight swept path to its gate centre,
/// and every pair of gate centres must be connected on the grid. Gates are
/// assumed well formed. Clearance is compared with [`ROUTE_TOLERANCE`]
/// allowed.
pub fn check_routes(field: &Field, radius: f64) -> Vec<FieldViolation> {
    let radius = radius - ROUTE_TOLERANCE;
    let inset = |p: Vec2| {
        p.x >= radius
            && p.y >= radius
            && p.x <= field.width - radius
            && p.y <= field.height - radius
    };
    let clear = |a: Vec2, b: Vec2| {
        // The field inset is convex, so a segment with both ends inside it
        // stays inside it.
        inset(a)
            && inset(b)
            && field
                .obstacles
                .iter()
                .all(|o| o.shape.dist_to_segment(a, b) >= radius)
    };
    let mut v = Vec::new();
    for g in &field.gates {
        for (i, p) in g.pads.iter().enumerate() {
            if !clear(*p, g.centre()) {
                v.push(FieldViolation::PadNotConnected {
                    gate: g.number,
                    pad: i,
                });
            }
        }
    }

    let grid = ClearanceGrid::build(field, radius, ROUTE_GRID_STEP);
    let labels = grid.as_ref().map(|g| g.components());
    let labels_of = |g: &Gate| -> Vec<u32> {
        let (Some(grid), Some(labels)) = (&grid, &labels) else {
            return Vec::new();
        };
        let c = g.centre();
        let mut found: Vec<u32> = grid
            .nodes_around(c)
            .into_iter()
            .filter(|&i| labels[i] != 0 && clear(c, grid.point(i)))
            .map(|i| labels[i])
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    };
    let gate_labels: Vec<Vec<u32>> = field.gates.iter().map(labels_of).collect();
    for i in 0..field.gates.len() {
        for j in i + 1..field.gates.len() {
            let connected = gate_labels[i].iter().any(|l| gate_labels[j].contains(l));
            if !connected {
                v.push(FieldViolation::RouteNotCertified {
                    from: field.gates[i].number,
                    to: field.gates[j].number,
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
    /// `None` when the grid would exceed [`ROUTE_GRID_MAX_NODES`].
    fn build(field: &'a Field, radius: f64, step: f64) -> Option<Self> {
        let nx = (field.width / step).floor() + 1.0;
        let ny = (field.height / step).floor() + 1.0;
        let nodes = nx * ny;
        if nodes.is_nan() || nodes > ROUTE_GRID_MAX_NODES as f64 {
            return None;
        }
        let (nx, ny) = (nx as usize, ny as usize);
        let cap = radius + step;
        let mut clearance = vec![cap; nx * ny];
        for o in &field.obstacles {
            let b = o.shape.bounds();
            let x0 = maths::max(((b.min.x - cap) / step).floor(), 0.0) as usize;
            let y0 = maths::max(((b.min.y - cap) / step).floor(), 0.0) as usize;
            let x1 = (maths::max(((b.max.x + cap) / step).ceil(), 0.0) as usize).min(nx - 1);
            let y1 = (maths::max(((b.max.y + cap) / step).ceil(), 0.0) as usize).min(ny - 1);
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
        Some(Self {
            field,
            radius,
            step,
            nx,
            ny,
            clearance,
        })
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
    /// penetrates no obstacle. Clearance is 1-Lipschitz, so if both ends
    /// clear by half a step more than the radius the segment does too;
    /// otherwise test the segment exactly. The field edge is linear and
    /// needs no segment test.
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

    /// The grid nodes at the corners of the cell containing `p` (one node if
    /// `p` is on the grid). Any of them may serve as the route's endpoint,
    /// so one obstructed corner does not decide the result (K7).
    fn nodes_around(&self, p: Vec2) -> Vec<usize> {
        let fx = (p.x / self.step).floor();
        let fy = (p.y / self.step).floor();
        let mut out = Vec::with_capacity(4);
        for (i, j) in [
            (fx, fy),
            (fx + 1.0, fy),
            (fx, fy + 1.0),
            (fx + 1.0, fy + 1.0),
        ] {
            if i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.ny {
                let idx = j as usize * self.nx + i as usize;
                if !out.contains(&idx) {
                    out.push(idx);
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- check 2

/// Check 2, ref-6 §9.1 [council]: "No static obstacle overlaps a gate area,
/// and no two gate areas overlap. Overlap means a shared region of positive
/// area. A shared boundary point or edge is allowed."
pub fn check_gate_overlaps(field: &Field) -> Vec<FieldViolation> {
    let mut v = Vec::new();
    for g in &field.gates {
        for o in &field.obstacles {
            if o.shape.overlaps_rect_interior(&g.area) {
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
/// ref-6, giving `4n(n+1)/30` up to 15 steps and `4n − 28` after).
pub fn attacker_travel(n: u32, cap: f64, accel: f64) -> f64 {
    (1..=n).map(|k| maths::min(cap, accel * f64::from(k))).sum()
}

/// Distance short of the target that still counts as covered when finding
/// the step count. A numerical convention of this validator, not a rule: it
/// keeps a figure that lands exactly on a step boundary in decimal from
/// being pushed a step later by binary rounding. Its cost is that a field
/// whose attacker needs to travel less than this much past a step boundary
/// is judged one step early, which can only reject a safe field, never
/// accept an unsafe one.
pub const IMPACT_TRAVEL_TOLERANCE: f64 = 1e-9;

/// The fewest movement steps that cover `distance`, saturating at
/// `u32::MAX` (a count that large is later than any representable tick, so
/// the check-3 comparison stays correct). Callers guarantee a finite
/// distance and positive, finite `cap` and `accel` ([`Rules::check`]).
///
/// Closed form plus a bounded correction, so tiny but legal figures (a
/// 1e-9 m/tick speed cap, say) cost no more than ref-6's (review M4).
fn steps_to_cover(distance: f64, cap: f64, accel: f64) -> u32 {
    let d = distance - IMPACT_TRAVEL_TOLERANCE;
    if d <= 0.0 {
        return 0;
    }
    // kc: the first step at which speed reaches the cap.
    // Rounding can put the estimate one off either way; beyond 2^53 the
    // adjustment cannot move it and is not needed, so it is bounded.
    let mut kc = maths::max((cap / accel).ceil(), 1.0);
    for _ in 0..2 {
        if kc > 1.0 && accel * (kc - 1.0) >= cap {
            kc -= 1.0;
        }
        if accel * kc < cap {
            kc += 1.0;
        }
    }
    // Distance covered after n steps (attacker_travel in closed form).
    let covered = |n: f64| {
        if n < kc {
            accel * n * (n + 1.0) / 2.0
        } else {
            accel * (kc - 1.0) * kc / 2.0 + cap * (n - kc + 1.0)
        }
    };
    let ramp = covered(kc - 1.0);
    let mut n = if d <= ramp {
        ((-1.0 + (1.0 + 8.0 * d / accel).sqrt()) / 2.0).ceil()
    } else {
        kc - 1.0 + ((d - ramp) / cap).ceil()
    };
    if n.is_nan() || n >= f64::from(u32::MAX) {
        return u32::MAX;
    }
    // The estimate is within a step or two of the answer.
    while covered(n) < d {
        n += 1.0;
    }
    while n > 0.0 && covered(n - 1.0) >= d {
        n -= 1.0;
    }
    maths::min(n, f64::from(u32::MAX)) as u32
}

/// Check 3's bound for every ordered pair of distinct gates and every
/// catalogue emitter, in gate order then catalogue order. Refused, with the
/// reasons, when the rules or the field are not sound enough to compute it.
pub fn earliest_impacts(
    field: &Field,
    rules: &Rules,
) -> Result<Vec<ImpactBound>, Vec<FieldViolation>> {
    let problems = rules.check();
    if !problems.is_empty() {
        return Err(problems.into_iter().map(FieldViolation::Rules).collect());
    }
    let wf = well_formed(field, rules);
    if !wf.is_empty() {
        return Err(wf);
    }
    Ok(impact_bounds(field, rules))
}

/// Check 3, ref-6 §9.1. Pairs are distinct gate entries, never compared by
/// number (K2).
fn impact_bounds(field: &Field, rules: &Rules) -> Vec<ImpactBound> {
    let cat = &rules.catalogue;
    let cap = rules.movement.speed_cap;
    let accel = rules.movement.max_acceleration();
    let last_deployment = rules.params.last_deployment_tick();
    let target_radius = cat.largest_radius();

    // (weapon, reach, flight). Each reach includes the play's own spatial
    // tolerances (C2, korg:5562), so the check stays conservative: a beam
    // contact within `BEAM_EPSILON` of range or tangency counts; a lob aim
    // point can be `LOB_EPSILON` past its maximum range (scatter is drawn
    // from the canonical maximum), and the blast reaches `LOB_EPSILON`
    // past its radius.
    let mut weapons: Vec<(ComponentId, f64, u32)> = Vec::new();
    for (id, b) in cat.beams() {
        weapons.push((id, b.range + target_radius + 2.0 * BEAM_EPSILON, 0));
    }
    for (id, l) in cat.lobs() {
        let scatter = cat.lob_scatter_fraction * l.max_range;
        let reach = l.max_range + scatter + l.blast_radius + 2.0 * LOB_EPSILON;
        weapons.push((id, reach, l.flight));
    }

    let mut out = Vec::new();
    for (si, src) in field.gates.iter().enumerate() {
        for (di, dst) in field.gates.iter().enumerate() {
            if si == di {
                continue;
            }
            let pad_distance = src
                .pads
                .iter()
                .map(|p| dst.area.dist_to_point(*p))
                .fold(f64::INFINITY, maths::min);
            for &(weapon, reach, flight) in &weapons {
                let travel = maths::max(pad_distance - reach, 0.0);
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
                    impact_tick: launch_tick.saturating_add(flight),
                    last_deployment,
                });
            }
        }
    }
    out
}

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
    use crate::field::{Gate, Inward, Obstacle};
    use crate::geom::{Circle, Rect};

    fn rules() -> Rules {
        Rules::ref9()
    }

    fn r1(x: f64) -> f64 {
        (x * 10.0).round() / 10.0
    }

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1))
    }

    fn wall(n: u32, x0: f64, y0: f64, x1: f64, y1: f64) -> Obstacle {
        Obstacle {
            number: n,
            shape: Shape::Polygon(rect(x0, y0, x1, y1).to_polygon().unwrap()),
        }
    }

    fn disc(n: u32, x: f64, y: f64, r: f64) -> Obstacle {
        Obstacle {
            number: n,
            shape: Shape::Circle(Circle {
                centre: Vec2::new(x, y),
                radius: r,
            }),
        }
    }

    fn gate(n: u32, x0: f64, y0: f64, inward: Inward) -> Gate {
        Gate::with_cell_pads(n, rect(x0, y0, x0 + 180.0, y0 + 120.0), inward, 30.0)
    }

    // A plain two-gate field that passes everything, for the failure tests.
    fn open_field() -> Field {
        Field {
            name: "open".into(),
            width: 1400.0,
            height: 900.0,
            gates: vec![
                gate(1, 30.0, 390.0, Inward::PlusX),
                gate(2, 1190.0, 390.0, Inward::MinusX),
            ],
            obstacles: vec![],
        }
    }

    fn bound(bounds: &[ImpactBound], from: u32, to: u32, w: ComponentId) -> &ImpactBound {
        bounds
            .iter()
            .find(|b| b.from == from && b.to == to && b.weapon == w)
            .unwrap()
    }

    // ------------------------------------------------ Crossroads and ref-6

    #[test]
    fn crossroads_passes_all_four_checks() {
        assert_eq!(check_field(&Field::crossroads(), &rules()), vec![]);
    }

    #[test]
    fn the_open_field_is_valid() {
        assert_eq!(check_field(&open_field(), &rules()), vec![]);
    }

    #[test]
    fn crossroads_figures_match_ref6() {
        let f = Field::crossroads();
        let g = |n| f.gate(n).unwrap().centre();
        assert_eq!(g(1).dist(g(2)).round(), 1160.0);
        assert_eq!(g(1).dist(g(3)).round(), 688.0);
        assert_eq!(g(2).dist(g(3)).round(), 688.0);
        assert_eq!(f.diagonal().round(), 1664.0);
        let bounds = earliest_impacts(&f, &rules()).unwrap();
        for (from, to) in [(1, 3), (2, 3), (3, 1), (3, 2)] {
            let b = bound(&bounds, from, to, ComponentId::B1);
            assert_eq!(r1(b.pad_distance), 492.4, "{from}->{to}");
        }
        for (from, to) in [(1, 2), (2, 1)] {
            assert_eq!(
                bound(&bounds, from, to, ComponentId::B1).pad_distance,
                995.0
            );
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

    /// ref-6 §9.1's table, on the nearest pairs of gates: weapon, effective
    /// reach, distance to travel, launch tick, earliest impact tick. The
    /// 1–2 pair is Astra's independent figures (cp1 review).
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
        let bounds = earliest_impacts(&Field::crossroads(), &rules()).unwrap();
        assert_eq!(bounds.len(), 6 * 5);
        for (from, to) in [(1, 3), (2, 3), (3, 1), (3, 2)] {
            for (weapon, reach, travel, launch, impact) in table {
                let b = bound(&bounds, from, to, weapon);
                assert_eq!(r1(b.reach), reach, "{weapon:?} reach");
                assert_eq!(r1(b.travel), travel, "{weapon:?} travel");
                assert_eq!(b.launch_tick, launch, "{weapon:?} launch");
                assert_eq!(b.impact_tick, impact, "{weapon:?} impact");
                assert!(b.passes());
            }
        }
        for (from, to) in [(1, 2), (2, 1)] {
            for (weapon, impact) in [(B1, 215), (B2, 197), (B3, 177), (L1, 187), (L2, 154)] {
                assert_eq!(bound(&bounds, from, to, weapon).impact_tick, impact);
            }
        }
        let earliest = bounds.iter().map(|b| b.impact_tick).min().unwrap();
        assert_eq!(earliest, 52);
        assert_eq!(rules().params.last_deployment_tick(), 46);
    }

    // ------------------------------------------------------------- K1 pads

    #[test]
    fn k1_coincident_pads_are_refused() {
        let mut f = open_field();
        let first = f.gates[0].pads[0];
        f.gates[0].pads = vec![first; 24];
        let v = check_field(&f, &rules());
        assert!(v.contains(&FieldViolation::PadsOverlap {
            gate: 1,
            a: 0,
            b: 1
        }));
        assert!(v.contains(&FieldViolation::PadsOverlap {
            gate: 1,
            a: 22,
            b: 23
        }));
    }

    #[test]
    fn k1_pads_20_m_apart_overlap() {
        let mut f = open_field();
        // Pad 1 is (195, 435); move it to 20 m below pad 0 at (195, 405).
        f.gates[0].pads[1] = Vec2::new(195.0, 425.0);
        assert!(
            check_field(&f, &rules()).contains(&FieldViolation::PadsOverlap {
                gate: 1,
                a: 0,
                b: 1
            })
        );
    }

    /// K1 residue: an overlap between pads that are not next to each other
    /// in the list is found too. Pad 4 moved to (172, 405) is still in
    /// deployment order (x 195, then 172, then 165) but 23 m from pad 0.
    #[test]
    fn k1_non_adjacent_overlapping_pads_are_found() {
        let mut f = open_field();
        f.gates[0].pads[4] = Vec2::new(172.0, 405.0);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::PadsOverlap {
                gate: 1,
                a: 0,
                b: 4
            }]
        );
    }

    #[test]
    fn k1_a_pad_disc_must_lie_inside_its_gate() {
        let mut f = open_field();
        // 1 m inside the gate's right edge: the centre is in, the disc is not.
        f.gates[0].pads[0] = Vec2::new(209.0, 405.0);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::BadPad { gate: 1, pad: 0 }]
        );
        let mut f = open_field();
        f.gates[0].pads[0] = Vec2::new(f64::NAN, 405.0);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::BadPad { gate: 1, pad: 0 }]
        );
    }

    #[test]
    fn k1_pads_out_of_deployment_order_are_refused() {
        let mut f = open_field();
        f.gates[1].pads.reverse();
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::PadsOutOfOrder { gate: 2 }]
        );
        let mut f = open_field();
        f.gates[0].pads.swap(5, 6);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::PadsOutOfOrder { gate: 1 }]
        );
    }

    #[test]
    fn k1_exactly_one_pad_per_roster_place() {
        let mut f = open_field();
        f.gates[0].pads.truncate(20);
        assert!(
            check_field(&f, &rules()).contains(&FieldViolation::WrongPadCount {
                gate: 1,
                pads: 20,
                needed: 24
            })
        );
        // A 25th pad, well clear of the others, is refused too.
        let mut f = open_field();
        f.gates[0] = Gate::with_cell_pads(1, rect(30.0, 390.0, 240.0, 510.0), Inward::PlusX, 30.0);
        assert_eq!(f.gates[0].pads.len(), 28);
        assert!(
            check_field(&f, &rules()).contains(&FieldViolation::WrongPadCount {
                gate: 1,
                pads: 28,
                needed: 24
            })
        );
    }

    #[test]
    fn k1_the_pad_must_hold_the_largest_unit() {
        let mut r = rules();
        r.params.launch_pad_radius = 11.0;
        assert_eq!(
            check_field(&open_field(), &r),
            vec![FieldViolation::Rules(RulesProblem::PadTooSmall {
                pad: 11.0,
                largest_unit: 12.0
            })]
        );
    }

    // ------------------------------------------------------ K2 numbering

    #[test]
    fn k2_duplicate_gate_numbers_are_refused_and_do_not_hide_check_3() {
        // Two gates close enough for a B3 to fire on tick 0, both numbered 1.
        let mut f = open_field();
        f.gates[1] = gate(1, 445.0, 390.0, Inward::MinusX);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::DuplicateGateNumber { number: 1 }]
        );
        // Renumbered, check 3 finds them.
        f.gates[1].number = 2;
        assert!(check_field(&f, &rules())
            .iter()
            .any(|x| matches!(x, FieldViolation::EarlyImpact { from: 1, to: 2, .. })));
    }

    #[test]
    fn k2_impact_pairs_are_entries_not_numbers() {
        // With duplicate numbers the public bound refuses rather than
        // silently skipping pairs.
        let mut f = open_field();
        f.gates[1].number = 1;
        assert_eq!(
            earliest_impacts(&f, &rules()),
            Err(vec![FieldViolation::DuplicateGateNumber { number: 1 }])
        );
        // And the enumeration itself pairs entries: two gates both numbered
        // 1 still give both ordered pairs for every weapon. Pairing by
        // number would give none.
        let per_pair = earliest_impacts(&open_field(), &rules()).unwrap().len() / 2;
        assert_eq!(impact_bounds(&f, &rules()).len(), 2 * per_pair);
    }

    #[test]
    fn k2_duplicate_obstacle_numbers_are_refused() {
        let mut f = open_field();
        f.obstacles.push(disc(4, 700.0, 200.0, 20.0));
        f.obstacles.push(disc(4, 700.0, 700.0, 20.0));
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::DuplicateObstacleNumber { number: 4 }]
        );
    }

    #[test]
    fn k2_a_field_needs_two_gates() {
        let mut f = open_field();
        f.gates.truncate(1);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::TooFewGates { count: 1 }]
        );
        f.gates.clear();
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::TooFewGates { count: 0 }]
        );
    }

    // ------------------------------------------------- K3 malformed input

    #[test]
    fn k3_a_gate_with_no_pads_is_refused_promptly() {
        let mut f = open_field();
        f.gates[0].pads.clear();
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::WrongPadCount {
                gate: 1,
                pads: 0,
                needed: 24
            }]
        );
        assert!(earliest_impacts(&f, &rules()).is_err());
    }

    #[test]
    fn k3_a_zero_area_gate_is_refused_without_panicking() {
        let mut f = open_field();
        f.gates[0].area = rect(30.0, 390.0, 30.0, 510.0);
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::BadGateArea { gate: 1 }]
        );
    }

    #[test]
    fn k3_non_finite_or_empty_dimensions_are_refused() {
        for (w, h) in [
            (f64::INFINITY, 900.0),
            (1400.0, f64::NAN),
            (0.0, 900.0),
            (-5.0, 900.0),
        ] {
            let mut f = open_field();
            f.width = w;
            f.height = h;
            let v = check_field(&f, &rules());
            assert_eq!(v.len(), 1, "{w} x {h}");
            assert!(matches!(v[0], FieldViolation::BadDimensions { .. }));
        }
    }

    #[test]
    fn k3_bad_movement_parameters_are_refused_before_computing() {
        let mut r = rules();
        r.movement.accel_divisor = 0.0;
        assert_eq!(
            earliest_impacts(&Field::crossroads(), &r),
            Err(vec![FieldViolation::Rules(RulesProblem::NotPositive(
                "accel_divisor"
            ))])
        );
        let mut r = rules();
        r.movement.speed_cap = -4.0;
        assert_eq!(
            check_field(&Field::crossroads(), &r),
            vec![FieldViolation::Rules(RulesProblem::NotPositive(
                "speed_cap"
            ))]
        );
    }

    #[test]
    fn k3_bad_circles_and_obstacles_outside_the_field_are_refused() {
        let mut f = open_field();
        f.obstacles.push(disc(1, 700.0, 450.0, 0.0));
        f.obstacles.push(disc(2, 700.0, 200.0, f64::NAN));
        f.obstacles.push(disc(3, 1390.0, 100.0, 20.0));
        f.obstacles.push(disc(4, 700.0, 880.0, 20.0)); // touches the edge: allowed
        assert_eq!(
            check_field(&f, &rules()),
            vec![
                FieldViolation::BadObstacle { obstacle: 1 },
                FieldViolation::BadObstacle { obstacle: 2 },
                FieldViolation::ObstacleOutsideField { obstacle: 3 },
            ]
        );
    }

    #[test]
    fn a_gate_outside_the_field_is_refused() {
        let mut f = open_field();
        f.gates[1] = gate(2, 1300.0, 390.0, Inward::MinusX);
        assert!(check_field(&f, &rules()).contains(&FieldViolation::GateOutsideField { gate: 2 }));
    }

    // ------------------------------------------------------- check 1, K7

    #[test]
    fn check_1_rejects_a_field_cut_in_two() {
        let mut f = open_field();
        f.obstacles.push(wall(1, 690.0, 0.0, 710.0, 900.0));
        assert_eq!(
            check_field(&f, &rules()),
            vec![FieldViolation::RouteNotCertified { from: 1, to: 2 }]
        );
    }

    #[test]
    fn check_1_measures_the_width_of_a_gap() {
        // A gap between two discs of radius 40, closed above and below by
        // walls that end inside the discs: 26 m passes, 22 m does not.
        let between = |gap: f64| {
            let mut f = open_field();
            let top = 450.0 - gap / 2.0 - 40.0;
            let bottom = 450.0 + gap / 2.0 + 40.0;
            f.obstacles.push(wall(1, 690.0, 0.0, 710.0, top));
            f.obstacles.push(wall(2, 690.0, bottom, 710.0, 900.0));
            f.obstacles.push(disc(3, 700.0, top, 40.0));
            f.obstacles.push(disc(4, 700.0, bottom, 40.0));
            f
        };
        assert_eq!(check_routes(&between(26.0), 12.0), vec![]);
        assert_eq!(
            check_routes(&between(22.0), 12.0),
            vec![FieldViolation::RouteNotCertified { from: 1, to: 2 }]
        );
    }

    fn corridor(top: f64, bottom: f64) -> Field {
        let mut f = open_field();
        f.obstacles.push(wall(1, 600.0, 0.0, 800.0, top));
        f.obstacles.push(wall(2, 600.0, bottom, 800.0, 900.0));
        f
    }

    #[test]
    fn k7_an_exact_26_4_m_corridor_on_a_grid_row_is_certified() {
        // ref-8 §9.1 check 1 [Ken]: "The test disc's radius is `1.10 × the
        // largest legal chassis radius`, currently 13.2 m." Tangential
        // contact is allowed ([agreed]), so a corridor exactly twice that
        // wide, centred on a grid row, is certified.
        assert_eq!(rules().reachability_radius(), 13.2);
        assert_eq!(check_field(&corridor(436.8, 463.2), &rules()), vec![]);
    }

    #[test]
    fn k7_an_offset_26_9_m_corridor_is_not_certified() {
        // 436.3–463.2 leaves the test disc's centre a band 449.5–450.0,
        // which holds the grid row y = 450: certified. Shifted down 0.75 m
        // the band is 450.25–450.75 and holds no grid row: a real route the
        // V0 grid cannot certify. This is the authoring restriction ref-8
        // §9.1 states, not a proof that no route exists.
        assert_eq!(check_field(&corridor(436.3, 463.2), &rules()), vec![]);
        assert_eq!(
            check_field(&corridor(437.05, 463.95), &rules()),
            vec![FieldViolation::RouteNotCertified { from: 1, to: 2 }]
        );
    }

    /// WI 5548, ref-8 §9.1 check 1 [Ken]: "The margin excludes routes that
    /// only barely accommodate the largest chassis". A corridor an L
    /// chassis (24 m) fits through with a metre to spare is now refused;
    /// 26.4 m is certified. Both corridors are centred on the grid row
    /// y = 450, so grid alignment does not decide either.
    #[test]
    fn the_reachability_margin_refuses_26_m_and_certifies_26_4_m() {
        assert_eq!(
            check_field(&corridor(437.0, 463.0), &rules()),
            vec![FieldViolation::RouteNotCertified { from: 1, to: 2 }]
        );
        assert_eq!(check_field(&corridor(436.8, 463.2), &rules()), vec![]);
        // The same gap between two discs (the shape check 1 was first
        // measured on): 26 m refused, 26.4 m certified.
        let between = |gap: f64| {
            let mut f = open_field();
            let top = 450.0 - gap / 2.0 - 40.0;
            let bottom = 450.0 + gap / 2.0 + 40.0;
            f.obstacles.push(wall(1, 690.0, 0.0, 710.0, top - 40.0));
            f.obstacles
                .push(wall(2, 690.0, bottom + 40.0, 710.0, 900.0));
            f.obstacles.push(disc(3, 700.0, top, 40.0));
            f.obstacles.push(disc(4, 700.0, bottom, 40.0));
            f
        };
        assert_eq!(
            check_field(&between(26.0), &rules()),
            vec![FieldViolation::RouteNotCertified { from: 1, to: 2 }]
        );
        assert_eq!(check_field(&between(26.4), &rules()), vec![]);
        // Without the margin (a 12 m disc) the 26 m corridor would pass:
        // the margin, not the chassis, refuses it.
        assert_eq!(check_routes(&corridor(437.0, 463.0), 12.0), vec![]);
    }

    /// The margin follows the largest chassis (ref-8 §9.1: "follows any
    /// change to that chassis radius") and is one named value in the rules
    /// data, not a literal.
    #[test]
    fn the_reachability_radius_follows_the_largest_chassis_and_the_margin() {
        let mut r = rules();
        assert_eq!(r.params.reachability_margin_percent, 10);
        r.params.reachability_margin_percent = 25;
        assert_eq!(r.reachability_radius(), 15.0);
        let mut r = rules();
        for c in r.catalogue.chassis.iter_mut() {
            if c.radius == 12.0 {
                c.radius = 10.0;
            }
        }
        assert_eq!(r.reachability_radius(), 11.0);
        // The launch-pad radius does not take the margin ([council]).
        assert_eq!(rules().params.launch_pad_radius, 12.0);
    }

    /// WI 5548: "Crossroads must still pass". Astra's witness (ref-8 review)
    /// has at least 1.8 m to spare at the outermost pad.
    #[test]
    fn crossroads_passes_check_1_at_13_2_m() {
        let f = Field::crossroads();
        assert_eq!(check_routes(&f, rules().reachability_radius()), vec![]);
        assert_eq!(check_field(&f, &rules()), vec![]);
    }

    #[test]
    fn k7_a_gate_centre_off_the_grid_uses_the_nodes_around_it() {
        let mut f = open_field();
        f.gates[0] = Gate::with_cell_pads(1, rect(30.5, 390.5, 210.5, 510.5), Inward::PlusX, 30.0);
        assert_eq!(f.gates[0].centre(), Vec2::new(120.5, 450.5));
        assert_eq!(check_field(&f, &rules()), vec![]);
    }

    /// K7 residue: the off-grid case where the old single node would fail.
    /// A small disc south-west of gate 1's centre (120.4, 450.4) leaves
    /// (120, 450) — both the floor node and the nearest (rounded) node —
    /// with less than 12 m clearance, while the centre and the node
    /// (121, 451) clear it (cp3 review: at (120.5, 450.5) rounding picked
    /// the clear node, so the old test could not fail). The route is still
    /// certified through the other nodes. (The disc is inside the gate, so
    /// only check_routes is called.)
    #[test]
    fn k7_a_blocked_floor_node_does_not_decide_the_route() {
        let mut f = open_field();
        f.gates[0] = Gate::with_cell_pads(1, rect(30.4, 390.4, 210.4, 510.4), Inward::PlusX, 30.0);
        let c = f.gates[0].centre();
        assert_eq!((c.x.round(), c.y.round()), (120.0, 450.0));
        let q = c - Vec2::new(1.0, 1.0) * (17.3 / 2f64.sqrt());
        f.obstacles.push(disc(1, q.x, q.y, 5.0));
        assert!(Vec2::new(120.0, 450.0).dist(q) - 5.0 < 12.0);
        assert!(Vec2::new(121.0, 451.0).dist(q) - 5.0 >= 12.0);
        let v = check_routes(&f, 12.0);
        assert!(
            !v.iter()
                .any(|x| matches!(x, FieldViolation::RouteNotCertified { .. })),
            "{v:?}"
        );
    }

    #[test]
    fn check_1_every_pad_needs_a_clear_path_to_its_centre() {
        // An obstacle touching gate 1's edge from outside cannot reach a
        // 12 m disc on any pad's path, because the pad discs lie inside the
        // gate. With a 20 m disc (check_routes called directly) the path
        // from pad (195, 435) passes within 18.5 m of it and is reported.
        let mut f = open_field();
        f.obstacles.push(disc(1, 225.0, 450.0, 15.0)); // touches gate 1's edge
        assert_eq!(check_field(&f, &rules()), vec![]);
        // Directly: a pad path blocked by an obstacle is reported.
        assert!(check_routes(&f, 20.0)
            .iter()
            .any(|x| matches!(x, FieldViolation::PadNotConnected { gate: 1, .. })));
    }

    /// A5 (korg:5558), Astra's fixture: the pad sweep at the ref-8 radius.
    /// Gate 1's west column of pads moves from x = 45 to x = 43 (still 13 m
    /// inside the gate's west edge at x = 30, legal under the 12 m pad
    /// reservation), and a wall ends at that edge. Each moved pad has 13 m
    /// of clearance: enough for a 12 m test disc, not for check 1's
    /// 13.2 m. The gate centre and the gate-to-gate route stay usable.
    #[test]
    fn check_1_sweeps_the_pads_at_the_margin_radius() {
        let mut f = open_field();
        let moved: Vec<Vec2> = f.gates[0]
            .pads
            .iter()
            .filter(|p| p.x == 45.0)
            .copied()
            .collect();
        assert_eq!(moved.len(), 4);
        for p in f.gates[0].pads.iter_mut().filter(|p| p.x == 45.0) {
            p.x = 43.0;
        }
        f.obstacles.push(wall(1, 10.0, 390.0, 30.0, 510.0));
        assert_eq!(rules().reachability_radius(), 13.2);
        assert_eq!(check_routes(&f, 12.0), vec![]);
        let v = check_field(&f, &rules());
        let mut cut: Vec<Vec2> = v
            .iter()
            .filter_map(|x| match x {
                FieldViolation::PadNotConnected { gate: 1, pad } => Some(f.gates[0].pads[*pad]),
                _ => None,
            })
            .collect();
        cut.sort_by(|a, b| a.y.total_cmp(&b.y));
        let want: Vec<Vec2> = moved.iter().map(|p| Vec2::new(43.0, p.y)).collect();
        assert_eq!(cut, want, "{v:?}");
        assert!(
            v.iter()
                .all(|x| matches!(x, FieldViolation::PadNotConnected { gate: 1, .. })),
            "only the moved pads: {v:?}"
        );
    }

    // ------------------------------------------------------------ check 2

    #[test]
    fn check_2_obstacle_in_a_gate_and_overlapping_gates() {
        let mut f = open_field();
        f.obstacles.push(disc(9, 220.0, 450.0, 15.0));
        assert_eq!(
            check_gate_overlaps(&f),
            vec![FieldViolation::ObstacleInGate {
                obstacle: 9,
                gate: 1
            }]
        );
        // Touching only is not overlap (ref-6 §9.1 check 2).
        f.obstacles[0] = disc(9, 225.0, 450.0, 15.0);
        assert_eq!(check_gate_overlaps(&f), vec![]);

        let mut g = open_field();
        g.gates[1] = gate(2, 200.0, 400.0, Inward::MinusX);
        assert!(check_field(&g, &rules()).contains(&FieldViolation::GatesOverlap { a: 1, b: 2 }));
        // Gates sharing an edge do not overlap.
        let mut g = open_field();
        g.gates[1] = gate(2, 210.0, 390.0, Inward::MinusX);
        assert!(!check_field(&g, &rules())
            .iter()
            .any(|x| matches!(x, FieldViolation::GatesOverlap { .. })));
    }

    // ------------------------------------------------------- check 3, K8

    #[test]
    fn check_3_rejects_gates_that_are_too_close() {
        let mut f = open_field();
        f.gates[1] = gate(2, 445.0, 390.0, Inward::MinusX);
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
        // B3 landing exactly on tick 46: travel for 47 steps is 4 × 47 − 28
        // = 160 m, plus 312 m reach, from the pad at x = 195.
        let mut f = open_field();
        f.gates[1] = gate(2, 195.0 + 160.0 + 312.0, 390.0, Inward::MinusX);
        let bounds = earliest_impacts(&f, &rules()).unwrap();
        let b3 = bound(&bounds, 1, 2, ComponentId::B3);
        assert_eq!(b3.impact_tick, 46);
        assert!(!b3.passes());
    }

    /// K8: each input to check 3 changed on its own, expected ticks worked
    /// by hand on Crossroads' nearest pair (1→3, 492.392 m).
    #[test]
    fn k8_check_3_follows_every_input() {
        use ComponentId::*;
        let f = Field::crossroads();
        let tick = |r: &Rules, w| bound(&earliest_impacts(&f, r).unwrap(), 1, 3, w).impact_tick;
        let set_beam = |r: &mut Rules, id, range| {
            for c in &mut r.catalogue.components {
                if let (true, crate::catalogue::ComponentKind::Beam(b)) = (c.id == id, &mut c.kind)
                {
                    b.range = range;
                }
            }
        };

        // B3 range 300 → 250: reach 262, travel 230.39, 4n − 28 ≥ 230.39
        // at n = 65, launch 64.
        let mut r = rules();
        set_beam(&mut r, B3, 250.0);
        assert_eq!(tick(&r, B3), 64);

        // L radius 12 → 10: B1 reach 160, travel 332.39, n = 91, launch 90.
        let mut r = rules();
        r.catalogue.chassis[2].radius = 10.0;
        assert_eq!(tick(&r, B1), 90);

        // L1 flight 40 → 50: launch 22, impact 72.
        let mut r = rules();
        for c in &mut r.catalogue.components {
            if let crate::catalogue::ComponentKind::Lob(l) = &mut c.kind {
                if c.id == L1 {
                    l.flight = 50;
                }
            }
        }
        assert_eq!(tick(&r, L1), 72);

        // Speed cap 4 → 5 (acceleration 1/3): 40 m in 15 steps, then 5n −
        // 35 ≥ 180.39 at n = 44, launch 43.
        let mut r = rules();
        r.movement.speed_cap = 5.0;
        assert_eq!(tick(&r, B3), 43);

        // Acceleration divisor 15 → 10: 22 m in 10 steps, then 4n − 18 ≥
        // 180.39 at n = 50, launch 49.
        let mut r = rules();
        r.movement.accel_divisor = 10.0;
        assert_eq!(tick(&r, B3), 49);

        // Scatter 3% → 0: L2 reach 628, still 0 m to travel, impact 60;
        // L1 reach 420, travel 72.39, 4n − 28 ≥ 72.39 at n = 26, launch
        // 25, impact 65.
        let mut r = rules();
        r.catalogue.lob_scatter_fraction = 0.0;
        assert_eq!((tick(&r, L1), tick(&r, L2)), (65, 60));
        let b = earliest_impacts(&f, &r).unwrap();
        // Each reach carries the lob tolerances (C2, korg:5562).
        assert_eq!(
            (bound(&b, 1, 3, L2).reach, bound(&b, 1, 3, L1).reach),
            (628.0 + 2.0 * LOB_EPSILON, 420.0 + 2.0 * LOB_EPSILON)
        );

        // Deployment interval 2 → 3: the last deployment is tick 69, and
        // B3's 52 now fails.
        let mut r = rules();
        r.params.deployment_interval = 3;
        assert!(check_field(&f, &r).contains(&FieldViolation::EarlyImpact {
            from: 1,
            to: 3,
            weapon: B3,
            tick: 52,
            last_deployment: 69,
        }));
    }

    // ------------------------------------------------------------ check 4

    #[test]
    fn check_4_rejects_a_small_field_and_accepts_equality() {
        let mut f = open_field();
        f.width = 800.0;
        f.height = 600.0;
        f.gates[1] = gate(2, 590.0, 390.0, Inward::MinusX);
        assert_eq!(
            check_diagonal(&f, &rules().catalogue),
            vec![FieldViolation::DiagonalTooShort {
                diagonal: 1000.0,
                needed: 1200.0
            }]
        );
        // 720 × 960 has a diagonal of exactly 1200: passes (K9).
        f.width = 720.0;
        f.height = 960.0;
        assert_eq!(f.diagonal(), 1200.0);
        assert_eq!(check_diagonal(&f, &rules().catalogue), vec![]);
    }

    // ------------------------------------------------------ K10 fairness

    #[test]
    fn k10_gate_and_obstacle_order_do_not_change_the_verdict() {
        // A field with several kinds of violation at once.
        let mut f = open_field();
        f.gates.push(gate(3, 300.0, 390.0, Inward::MinusX)); // too close to gate 1
        f.obstacles.push(wall(1, 690.0, 0.0, 710.0, 900.0)); // cuts 1 and 3 from 2
        f.obstacles.push(disc(2, 1200.0, 450.0, 15.0)); // inside gate 2
        f.obstacles.push(disc(3, 900.0, 100.0, 30.0)); // harmless
        let mut g = f.clone();
        g.gates.reverse();
        g.obstacles.reverse();
        let mut gates_only = f.clone();
        gates_only.gates.reverse();
        let mut obstacles_only = f.clone();
        obstacles_only.obstacles.reverse();

        // Unordered pairs are normalised; ordered impact pairs keep their
        // direction.
        let norm = |v: Vec<FieldViolation>| {
            let mut s: Vec<String> = v
                .into_iter()
                .map(|x| match x {
                    FieldViolation::RouteNotCertified { from, to } => {
                        format!("Route {}-{}", from.min(to), from.max(to))
                    }
                    FieldViolation::GatesOverlap { a, b } => {
                        format!("GatesOverlap {}-{}", a.min(b), a.max(b))
                    }
                    other => format!("{other:?}"),
                })
                .collect();
            s.sort();
            s
        };
        let a = norm(check_field(&f, &rules()));
        let kinds: std::collections::BTreeSet<&str> = a
            .iter()
            .map(|s| s.split([' ', '{']).next().unwrap())
            .collect();
        assert!(kinds.len() >= 4, "{kinds:?}");
        assert_eq!(a, norm(check_field(&g, &rules())));
        assert_eq!(a, norm(check_field(&gates_only, &rules())));
        assert_eq!(a, norm(check_field(&obstacles_only, &rules())));
    }

    /// M4: the closed form agrees with the step-by-step sum it replaced,
    /// for ref-6 and for awkward figures, at every distance that is a step
    /// boundary and just either side of one.
    #[test]
    fn m4_steps_to_cover_matches_the_sum() {
        for (cap, accel) in [
            (4.0, 4.0 / 15.0),
            (5.0, 0.5),
            (3.0, 0.7),
            (1.0, 1.0),
            (2.5, 3.0),
        ] {
            assert_eq!(steps_to_cover(0.0, cap, accel), 0);
            for n in 1..=200u32 {
                let at = attacker_travel(n, cap, accel);
                assert_eq!(steps_to_cover(at, cap, accel), n, "{cap} {accel} at {n}");
                assert_eq!(steps_to_cover(at + 1e-6, cap, accel), n + 1);
                assert_eq!(steps_to_cover(at - 1e-6, cap, accel), n);
            }
        }
    }

    /// M4: finite but extreme figures finish at once. A 1e-9 m/tick speed
    /// cap needs more steps than a u32 holds to cross Crossroads, which
    /// saturates and passes check 3 (no shot can arrive early).
    #[test]
    fn m4_a_tiny_speed_cap_finishes_promptly() {
        let mut r = rules();
        r.movement.speed_cap = 1e-9;
        let started = std::time::Instant::now();
        let bounds = earliest_impacts(&Field::crossroads(), &r).unwrap();
        assert!(started.elapsed().as_secs_f64() < 1.0);
        assert!(bounds.iter().all(|b| b.passes()));
        assert!(bounds.iter().any(|b| b.steps == u32::MAX));
        assert_eq!(steps_to_cover(1e300, 1e-300, 1e-300), u32::MAX);
        assert_eq!(steps_to_cover(100.0, 4.0, 1e-300), u32::MAX);
    }

    /// M4: rules whose derived figures do not fit are refused up front.
    #[test]
    fn m4_unrepresentable_deployment_ticks_and_zero_acceleration_are_refused() {
        let mut r = rules();
        r.params.deployment_interval = u32::MAX;
        assert!(r
            .check()
            .contains(&RulesProblem::TooLarge("last deployment tick")));
        let mut r = rules();
        r.movement.speed_cap = 1e-300;
        r.movement.accel_divisor = 1e300;
        assert!(r
            .check()
            .contains(&RulesProblem::NotPositive("max_acceleration")));
    }

    /// M4: a gate a kilometre long and a third of a cell high has no rows;
    /// one with too many columns on its own has none either. Both come back
    /// at once with no pads.
    #[test]
    fn m4_degenerate_cell_grids_give_no_pads_promptly() {
        let started = std::time::Instant::now();
        let thin = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(1e15, 10.0));
        assert!(Gate::with_cell_pads(1, thin, Inward::PlusX, 30.0)
            .pads
            .is_empty());
        let long = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(3.0e5 + 30.0, 30.0));
        assert!(Gate::with_cell_pads(1, long, Inward::PlusX, 30.0)
            .pads
            .is_empty());
        assert!(started.elapsed().as_secs_f64() < 1.0);
    }

    /// ref-7 §9.1 [council]: no two static obstacles overlap in positive
    /// area; touching is allowed. Crossroads passes.
    #[test]
    fn overlapping_obstacles_are_refused_and_touching_ones_are_not() {
        let overlaps = |f: &Field| {
            well_formed(f, &rules())
                .into_iter()
                .filter(|v| matches!(v, FieldViolation::ObstaclesOverlap { .. }))
                .collect::<Vec<_>>()
        };
        assert_eq!(overlaps(&Field::crossroads()), vec![]);
        let mut f = Field::crossroads();
        // Same west, north and south edges as obstacle 1, shorter east edge.
        f.obstacles.push(wall(12, 620.0, 380.0, 700.0, 520.0));
        f.obstacles.push(disc(13, 450.0, 715.0, 6.0)); // inside disc 5's rim
        f.obstacles.push(wall(14, 780.0, 380.0, 800.0, 400.0)); // touches 1
        f.obstacles.push(disc(15, 1050.0, 600.0, 10.0)); // touches 3's east face
        assert_eq!(
            overlaps(&f),
            vec![
                FieldViolation::ObstaclesOverlap { a: 1, b: 12 },
                FieldViolation::ObstaclesOverlap { a: 5, b: 13 },
            ]
        );
    }
}
