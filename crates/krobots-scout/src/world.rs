//! What the scout plans around on one call (§4): its blockers, its threats
//! and the clearance and temperature tests over them.

use crate::constants::{AGE, BLOCK_RADIUS, CLEARANCE_TOLERANCE, KEEP_AWAY};
use crate::TempBlock;
use krobots_api::catalogue::{Chassis, SizeClass};
use krobots_api::clearance::BlockRegion;
use krobots_api::geom::{point_segment_dist, Circle, Rect, Vec2};
use krobots_api::maths;
use krobots_api::program::{FriendStatus, View};
use krobots_api::sensing::{BlockShape, Cell, UnitState};

/// A segment's ends in increasing `(x, y)` order (§2: "Evaluate an
/// undirected segment's distance with endpoints in increasing `(x, y)`
/// order").
pub(crate) fn canonical(a: Vec2, b: Vec2) -> (Vec2, Vec2) {
    if (a.x, a.y) <= (b.x, b.y) {
        (a, b)
    } else {
        (b, a)
    }
}

/// Whether a distance passes a clearance test at radius `rho` (§2): "Apply
/// the clearance tolerance by testing `distance ≥ required_clearance −
/// 1e−9`."
pub(crate) fn passes(distance: f64, rho: f64) -> bool {
    distance >= rho - CLEARANCE_TOLERANCE
}

/// One blocker's shape.
#[derive(Clone, Debug)]
pub(crate) enum Shape {
    /// A discovered block's region, through the public helper (§4.1).
    Region(BlockRegion),
    /// A disc: a pad, a stunned enemy, a temporary block or a friend on the
    /// destination.
    Disc(Circle),
}

/// A blocker (§4): a closed region the scout's footprint must not enter,
/// with a box holding all of it, or `None` when it is empty.
#[derive(Clone, Debug)]
pub(crate) struct Blocker {
    pub shape: Shape,
    pub bounds: Option<Rect>,
}

impl Blocker {
    fn region(cell: Cell, shape: &BlockShape) -> Self {
        let region = BlockRegion::of(cell, shape);
        let bounds = match &region {
            BlockRegion::Hull(h) => h.first().map(|&p0| {
                h.iter().fold(Rect { min: p0, max: p0 }, |r, &p| Rect {
                    min: Vec2::new(maths::min(r.min.x, p.x), maths::min(r.min.y, p.y)),
                    max: Vec2::new(maths::max(r.max.x, p.x), maths::max(r.max.y, p.y)),
                })
            }),
            BlockRegion::Disc { circle, square } => {
                let min = Vec2::new(
                    maths::max(square.min.x, circle.centre.x - circle.radius),
                    maths::max(square.min.y, circle.centre.y - circle.radius),
                );
                let max = Vec2::new(
                    maths::min(square.max.x, circle.centre.x + circle.radius),
                    maths::min(square.max.y, circle.centre.y + circle.radius),
                );
                (min.x <= max.x && min.y <= max.y).then_some(Rect { min, max })
            }
        };
        Self {
            shape: Shape::Region(region),
            bounds,
        }
    }

    pub(crate) fn disc(c: Circle) -> Self {
        Self {
            shape: Shape::Disc(c),
            bounds: Some(Rect {
                min: Vec2::new(c.centre.x - c.radius, c.centre.y - c.radius),
                max: Vec2::new(c.centre.x + c.radius, c.centre.y + c.radius),
            }),
        }
    }

    /// The distance from `p` to the blocker: zero inside it.
    pub(crate) fn dist_to_point(&self, p: Vec2) -> f64 {
        match &self.shape {
            Shape::Region(r) => r.dist_to_point(p),
            Shape::Disc(c) => c.dist_to_point(p),
        }
    }

    /// The distance from the undirected segment `ab` to the blocker, its
    /// ends taken in increasing `(x, y)` order.
    pub(crate) fn dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        let (a, b) = canonical(a, b);
        match &self.shape {
            Shape::Region(r) => r.dist_to_segment(a, b),
            Shape::Disc(c) => c.dist_to_segment(a, b),
        }
    }

    /// Whether every point of the box `[lo, hi]` is certainly clear of the
    /// blocker at radius `rho`: the box is further than `rho` from the
    /// blocker's bounds, with a margin far above rounding. Skipping such a
    /// test never changes its outcome; it is not a cache.
    pub(crate) fn far_from(&self, lo: Vec2, hi: Vec2, rho: f64) -> bool {
        let Some(b) = self.bounds else {
            return true;
        };
        let m = rho + 1e-6;
        hi.x < b.min.x - m || lo.x > b.max.x + m || hi.y < b.min.y - m || lo.y > b.max.y + m
    }
}

/// Everything the scout plans around on one call, and its words for a
/// cache key.
#[derive(Clone, Debug)]
pub(crate) struct World {
    pub width: f64,
    pub height: f64,
    /// The blockers of §4 items 1 to 5 and, in travelling mode, 6. The
    /// field's outside (item 7) is [`World::edge_dist_to_point`].
    pub blockers: Vec<Blocker>,
    /// How many of `blockers` come first and are the base layer: the
    /// discovered blocks and the pads.
    pub base: usize,
    /// Words naming every blocker, the base's first: equal words, equal
    /// blockers.
    pub key: Vec<u64>,
    /// The length of `key` that names the base layer.
    pub base_key: usize,
    /// The threat positions (§4), empty with keep-away disabled.
    pub threats: Vec<Vec2>,
}

fn push_vec(w: &mut Vec<u64>, p: Vec2) {
    w.extend([p.x.to_bits(), p.y.to_bits()]);
}

fn push_circle(w: &mut Vec<u64>, tag: u64, c: &Circle) {
    w.push(tag);
    push_vec(w, c.centre);
    w.push(c.radius.to_bits());
}

/// The threat positions (§4, `scout-2` [Ken]): "When keep-away is enabled,
/// the threat set consists of every contact whose latest ordinary
/// observation reports an active enemy, protected or not, of an observed
/// size class other than XS, on a tick `s` with `0 ≤ t − s < AGE`. When
/// keep-away is disabled the threat set is empty. A threat's position is
/// its last observed centre, never extrapolated." The XS exclusion applies
/// only here: a stunned XS contact is still a blocker ([`World::new`]).
pub(crate) fn threats(view: &View, keep_away: bool) -> Vec<Vec2> {
    if !keep_away {
        return Vec::new();
    }
    let t = view.tick;
    view.picture
        .contacts
        .iter()
        .filter(|c| {
            matches!(c.state, UnitState::Active { .. })
                && c.size != SizeClass::XS
                && t >= c.tick
                && t - c.tick < AGE
        })
        .map(|c| c.pos)
        .collect()
}

/// Whether `p` is closer than `K` to any of `threats`.
pub(crate) fn hot(threats: &[Vec2], p: Vec2) -> bool {
    threats.iter().any(|&q| p.dist(q) < KEEP_AWAY)
}

impl World {
    /// The blockers of items 1 to 5 and the threats on tick `view.tick`,
    /// with the current temporary `blocks`.
    pub(crate) fn new(view: &View, blocks: &[TempBlock], keep_away: bool) -> Self {
        let t = view.tick;
        let mut blockers = Vec::new();
        let mut key = Vec::new();
        // 1. Every discovered obstacle block, each independently.
        for o in &view.picture.obstacles {
            for (cell, shape) in &o.blocks {
                blockers.push(Blocker::region(*cell, shape));
                key.extend([1, cell.0 as u64, cell.1 as u64]);
                match shape {
                    BlockShape::Polygon(v) => {
                        key.push(v.len() as u64);
                        v.iter().for_each(|&p| push_vec(&mut key, p));
                    }
                    BlockShape::Round { arcs, chords } => {
                        key.push(arcs.len() as u64);
                        for a in arcs {
                            [a.from, a.mid, a.to]
                                .into_iter()
                                .for_each(|p| push_vec(&mut key, p));
                        }
                        key.push(chords.len() as u64);
                        for &(a, b) in chords {
                            push_vec(&mut key, a);
                            push_vec(&mut key, b);
                        }
                    }
                }
            }
        }
        // 2. Own pads still to deploy, by the roster schedule.
        let pad_radius = view.mechanics.params.launch_pad_radius;
        for e in view.roster {
            if e.deploys_on > t {
                let c = Circle {
                    centre: e.pad,
                    radius: pad_radius,
                };
                push_circle(&mut key, 2, &c);
                blockers.push(Blocker::disc(c));
            }
        }
        // 3. Recorded pads not of its own roster and never seen open.
        for p in &view.picture.pads {
            let own = view.roster.iter().any(|e| e.pad == p.disc.centre);
            if !own && p.seen_open.is_none() {
                push_circle(&mut key, 3, &p.disc);
                blockers.push(Blocker::disc(p.disc));
            }
        }
        let base = blockers.len();
        let base_key = key.len();
        // 4. Enemies observed stunned within the ordinary reboot time.
        let reboot = view.mechanics.params.reboot_ticks;
        let cat = &view.mechanics.catalogue;
        for c in &view.picture.contacts {
            if c.state == UnitState::Stunned && t >= c.tick && t - c.tick < reboot {
                let radius = match c.size {
                    SizeClass::XS => cat.scout.radius,
                    SizeClass::S => cat.chassis(Chassis::S).radius,
                    SizeClass::M => cat.chassis(Chassis::M).radius,
                    SizeClass::L => cat.chassis(Chassis::L).radius,
                };
                let d = Circle {
                    centre: c.pos,
                    radius,
                };
                push_circle(&mut key, 4, &d);
                blockers.push(Blocker::disc(d));
            }
        }
        // 5. Unexpired temporary blocks (the caller has discarded expired
        // ones).
        for b in blocks {
            let d = Circle {
                centre: b.centre,
                radius: BLOCK_RADIUS,
            };
            push_circle(&mut key, 5, &d);
            blockers.push(Blocker::disc(d));
        }
        let threats = threats(view, keep_away);
        Self {
            width: view.arena.width,
            height: view.arena.height,
            blockers,
            base,
            key,
            base_key,
            threats,
        }
    }

    /// Item 6, in travelling mode (§6): "if an active friend other than the
    /// scout has its centre at most `r + r_f` from `D` [...] that friend's
    /// reported footprint is a blocker for this call. Every such friend is
    /// included."
    pub(crate) fn add_friends_on(&mut self, view: &View, d: Vec2) {
        let r = view.spec.radius;
        for f in view.team {
            if f.roster_index == view.me.roster_index {
                continue;
            }
            if let FriendStatus::Active { pos, .. } = f.status {
                let rf = view.roster[f.roster_index].spec.radius;
                if pos.dist(d) <= r + rf {
                    let c = Circle {
                        centre: pos,
                        radius: rf,
                    };
                    push_circle(&mut self.key, 6, &c);
                    self.blockers.push(Blocker::disc(c));
                }
            }
        }
    }

    /// The distance from `p` to the outside of the field: zero outside.
    pub(crate) fn edge_dist_to_point(&self, p: Vec2) -> f64 {
        maths::max(
            maths::min(
                maths::min(maths::min(p.x, p.y), self.width - p.x),
                self.height - p.y,
            ),
            0.0,
        )
    }

    /// The distance from a segment to the outside of the field: the field
    /// is convex, so the lesser of its ends'.
    pub(crate) fn edge_dist_to_segment(&self, a: Vec2, b: Vec2) -> f64 {
        maths::min(self.edge_dist_to_point(a), self.edge_dist_to_point(b))
    }

    /// Whether `p` is clear at radius `rho` (§4).
    pub(crate) fn clear_point(&self, p: Vec2, rho: f64) -> bool {
        passes(self.edge_dist_to_point(p), rho)
            && self
                .blockers
                .iter()
                .all(|b| b.far_from(p, p, rho) || passes(b.dist_to_point(p), rho))
    }

    /// Whether the segment `ab` is clear at radius `rho` (§4).
    pub(crate) fn clear_segment(&self, a: Vec2, b: Vec2, rho: f64) -> bool {
        let lo = Vec2::new(maths::min(a.x, b.x), maths::min(a.y, b.y));
        let hi = Vec2::new(maths::max(a.x, b.x), maths::max(a.y, b.y));
        passes(self.edge_dist_to_segment(a, b), rho)
            && self
                .blockers
                .iter()
                .all(|bl| bl.far_from(lo, hi, rho) || passes(bl.dist_to_segment(a, b), rho))
    }

    /// Whether `p` is hot (§4): "closer than `K` to any threat's position
    /// [...] exactly `K` is cold".
    pub(crate) fn hot(&self, p: Vec2) -> bool {
        hot(&self.threats, p)
    }

    /// Whether every point of the segment `ab` is cold.
    pub(crate) fn cold_segment(&self, a: Vec2, b: Vec2) -> bool {
        let (a, b) = canonical(a, b);
        self.threats
            .iter()
            .all(|&q| point_segment_dist(q, a, b) >= KEEP_AWAY)
    }

    /// The distance from `p` to its nearest threat.
    pub(crate) fn nearest_threat(&self, p: Vec2) -> f64 {
        self.threats
            .iter()
            .map(|&q| p.dist(q))
            .fold(f64::INFINITY, maths::min)
    }

    /// Words naming the threats, for a cache key.
    pub(crate) fn threat_key(&self) -> Vec<u64> {
        let mut w = Vec::with_capacity(1 + 2 * self.threats.len());
        w.push(self.threats.len() as u64);
        self.threats.iter().for_each(|&p| push_vec(&mut w, p));
        w
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn region(cell: Cell, shape: &BlockShape) -> Blocker {
        Blocker::region(cell, shape)
    }

    /// A world of these blockers and no threats.
    pub(crate) fn world(width: f64, height: f64, blockers: Vec<Blocker>) -> World {
        World {
            width,
            height,
            base: blockers.len(),
            blockers,
            key: Vec::new(),
            base_key: 0,
            threats: Vec::new(),
        }
    }

    #[test]
    fn the_field_edge_is_a_blocker() {
        let w = world(100.0, 50.0, Vec::new());
        assert_eq!(w.edge_dist_to_point(Vec2::new(10.0, 20.0)), 10.0);
        assert_eq!(w.edge_dist_to_point(Vec2::new(-1.0, 20.0)), 0.0);
        assert!(w.clear_point(Vec2::new(6.0, 6.0), 6.0));
        assert!(w.clear_point(Vec2::new(6.0 - 1e-9, 6.0), 6.0));
        assert!(!w.clear_point(Vec2::new(6.0 - 1e-8, 6.0), 6.0));
        assert!(!w.clear_segment(Vec2::new(50.0, 25.0), Vec2::new(50.0, 49.0), 3.0));
    }

    /// Exactly `K` is cold (§4).
    #[test]
    fn exactly_160_m_is_cold() {
        let mut w = world(1000.0, 1000.0, Vec::new());
        w.threats = vec![Vec2::new(100.0, 100.0)];
        assert!(!w.hot(Vec2::new(260.0, 100.0)));
        assert!(w.hot(Vec2::new(259.999_999_999, 100.0)));
        assert!(w.cold_segment(Vec2::new(260.0, 0.0), Vec2::new(260.0, 300.0)));
        assert!(!w.cold_segment(Vec2::new(259.0, 0.0), Vec2::new(261.0, 300.0)));
    }
}
