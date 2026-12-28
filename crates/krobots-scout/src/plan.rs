//! Choosing where to go (§6): mode, direct route, start node, reachable
//! set, target, route, end point, aim point and arrival, with the optional
//! caches §9 permits.

use crate::constants::{ARRIVE, CLEARANCE, GRID, KEEP_AWAY};
use crate::grid::{edge_cost, Grid, Layer};
use crate::motion::{toward, Mover, HOLD};
use crate::world::{canonical, World};
use crate::Node;
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::maths;
use krobots_api::movement::MoveCommand;
use std::collections::VecDeque;
use std::sync::Arc;

/// The scout as one call sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Me {
    pub centre: Vec2,
    pub heading: f64,
    pub speed: f64,
    pub radius: f64,
    pub mover: Mover,
}

/// What kind of route a plan made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Route {
    /// The single point `D` (§6 *Direct route*).
    Direct,
    /// A grid route to target node `target`, with `cost(S)`.
    Grid { target: Node, cost: u64 },
    /// No start node: zero speed and zero turn.
    BoxedIn,
}

/// One plan's result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Planned {
    pub command: MoveCommand,
    pub route: Route,
    pub arrived: bool,
    /// The aim point `A`, if there is a route.
    pub aim: Option<Vec2>,
}

/// The caches of one controller instance (§9): "Cached geometry, graph
/// data and search results may be omitted from replay state only when
/// discarding every cache before any call would leave that call's command
/// and resulting declared state identical." Every entry is a pure function
/// of the words it is keyed on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cache {
    /// The grid, by field size.
    grid: Option<((u64, u64), Grid)>,
    /// The base layer (discovered blocks and pads), by its blocker words.
    base: Option<(Vec<u64>, Layer)>,
    /// The whole layer, by every blocker's words.
    layer: Option<(Vec<u64>, Arc<Layer>)>,
    /// Bumped whenever `layer` is replaced.
    generation: u64,
    /// The heat map, by the threat words.
    heat: Option<(Vec<u64>, Arc<Heat>)>,
    /// Bumped whenever the heat map's contents change.
    heat_generation: u64,
    /// The travelling-mode components and searches.
    travel: Option<Travel>,
    /// The last escape-mode search: layer and heat generations, start node,
    /// and its target, costs and whether it found a cold node.
    escape: Option<((u64, u64, usize), Found)>,
}

/// Which nodes are hot and which edges cold (§4, §5.4), over the whole
/// grid: an exact evaluation of [`World::hot`] and [`World::cold_segment`]
/// for every node and edge.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Heat {
    hot: Vec<bool>,
    /// Bit `d` set: the edge in direction `d` is cold.
    cold: Vec<u8>,
}

impl Heat {
    /// Nodes and edges far from every threat are cold by construction;
    /// those near one are tested against it.
    pub(crate) fn build(grid: &Grid, world: &World) -> Self {
        let mut hot = vec![false; grid.len()];
        let mut cold = vec![0xffu8; grid.len()];
        let reach = KEEP_AWAY + 2.0 * GRID;
        for &q in &world.threats {
            let lo = Vec2::new(q.x - reach, q.y - reach);
            let hi = Vec2::new(q.x + reach, q.y + reach);
            let (r0, r1, c0, c1) = grid.span(lo, hi);
            // Each node's distance to the threat, once.
            let width = c1 - c0 + 1;
            let mut dist = Vec::with_capacity((r1 - r0 + 1) * width);
            for row in r0..=r1 {
                for column in c0..=c1 {
                    dist.push(grid.point(row * grid.columns + column).dist(q));
                }
            }
            let dist_of = |j: usize| {
                let (row, column) = (j / grid.columns, j % grid.columns);
                if (r0..=r1).contains(&row) && (c0..=c1).contains(&column) {
                    dist[(row - r0) * width + column - c0]
                } else {
                    grid.point(j).dist(q)
                }
            };
            for row in r0..=r1 {
                for column in c0..=c1 {
                    let i = row * grid.columns + column;
                    let p = grid.point(i);
                    let di = dist[(row - r0) * width + column - c0];
                    if di < KEEP_AWAY {
                        hot[i] = true;
                    }
                    for d in 2..6 {
                        let Some(j) = grid.neighbour(i, d) else {
                            continue;
                        };
                        let near = maths::min(di, dist_of(j));
                        // Every point of an edge (at most 14.15 m long) is
                        // within 7.1 m of an end: with both ends 8 m beyond
                        // `K` the edge is cold. With an end hot by more
                        // than rounding, the edge is hot. Only the band
                        // between needs the exact test.
                        let hot_edge = if near >= KEEP_AWAY + 8.0 {
                            false
                        } else if near < KEEP_AWAY - 1e-6 {
                            true
                        } else {
                            let (a, b) = canonical(p, grid.point(j));
                            point_segment_dist(q, a, b) < KEEP_AWAY
                        };
                        if hot_edge {
                            cold[i] &= !(1 << d);
                            cold[j] &= !(1 << ((d + 4) % 8));
                        }
                    }
                }
            }
        }
        Self { hot, cold }
    }
}

/// Travelling-mode graph data for one layer and one threat set.
#[derive(Clone, Debug)]
struct Travel {
    generation: u64,
    heat: u64,
    /// Nodes of components explored to exhaustion without meeting the
    /// start node of the search that explored them. Whole components, so
    /// for any start node outside them, no candidate in them is in `R`.
    excluded: Vec<bool>,
    /// Searches made, by destination: target node index, each node's cost
    /// to it where settled, and the cost up to which every node is settled.
    searches: Vec<Search>,
}

/// A search's target, each node's cost to it, and whether the target is
/// cold.
type Found = (usize, Arc<Vec<u32>>, bool);

/// One travelling search: destination bits, target node index, each
/// node's cost to it (`u32::MAX` where not settled), and the cost up to
/// which every node is settled.
type Search = ((u64, u64), usize, Arc<Vec<u32>>, u32);

/// The mode-dependent allowed graph (§5.4).
struct Allowed<'a> {
    grid: &'a Grid,
    layer: &'a Layer,
    heat: &'a Heat,
    escape: bool,
}

impl Allowed<'_> {
    fn node(&self, i: usize) -> bool {
        self.layer.free[i] && (self.escape || !self.heat.hot[i])
    }

    /// The neighbour in direction `d`, if the edge to it is allowed. The
    /// caller has established that node `i` is allowed.
    fn edge(&self, i: usize, d: usize) -> Option<usize> {
        // A joined bit is only ever set toward a neighbour that exists.
        if !self.layer.joined(i, d) {
            return None;
        }
        let j = i.wrapping_add_signed(self.grid.offset(d));
        (self.node(j) && (self.escape || self.heat.cold[i] & (1 << d) != 0)).then_some(j)
    }

    /// The nodes joined to `s` through allowed nodes and edges, `s`
    /// included, in breadth-first order.
    fn component(&self, s: usize) -> Vec<usize> {
        let mut seen = vec![false; self.grid.len()];
        let mut out = vec![s];
        seen[s] = true;
        let mut q = VecDeque::from([s]);
        while let Some(i) = q.pop_front() {
            for d in 0..8 {
                if let Some(j) = self.edge(i, d) {
                    if !seen[j] {
                        seen[j] = true;
                        out.push(j);
                        q.push_back(j);
                    }
                }
            }
        }
        out
    }

    /// A search from `t` toward `s`: each node's cost from `t` where
    /// settled (`u32::MAX` elsewhere); if `s` was reached, the cost up to
    /// which every node is settled, `cost(s) + 14`; and the nodes settled.
    /// Without `s` the search exhausts `t`'s component.
    fn search_to(&self, t: usize, s: usize) -> (Vec<u32>, Option<u32>, Vec<usize>) {
        const B: usize = 15;
        let mut cost = vec![u32::MAX; self.grid.len()];
        cost[t] = 0;
        let mut buckets: [Vec<usize>; B] = Default::default();
        buckets[0].push(t);
        let mut pending = 1usize;
        let mut c = 0u32;
        let mut limit: Option<u32> = None;
        let mut settled = Vec::new();
        while pending > 0 && limit.is_none_or(|l| c <= l) {
            let mut here = std::mem::take(&mut buckets[c as usize % B]);
            pending -= here.len();
            for &i in &here {
                if cost[i] != c {
                    continue;
                }
                settled.push(i);
                if i == s {
                    limit = Some(c + MAX_EDGE);
                }
                for d in 0..8 {
                    if let Some(j) = self.edge(i, d) {
                        let next = c + edge_cost(d);
                        if next < cost[j] {
                            cost[j] = next;
                            buckets[next as usize % B].push(j);
                            pending += 1;
                        }
                    }
                }
            }
            here.clear();
            if buckets[c as usize % B].is_empty() {
                buckets[c as usize % B] = here;
            }
            c += 1;
        }
        // Tentative costs beyond the limit are not settled.
        if let Some(l) = limit {
            cost.iter_mut()
                .filter(|x| **x > l)
                .for_each(|x| *x = u32::MAX);
        }
        (cost, limit, settled)
    }

    /// The cold node with the least path cost from `s`, the lowest on a
    /// tie, if `s`'s component has one: every node of a cost is settled
    /// when its bucket is taken, so the first bucket holding a cold node
    /// holds all the cold nodes of that cost.
    fn nearest_cold(&self, s: usize, heat: &Heat) -> Option<usize> {
        const B: usize = 15;
        let mut cost = vec![u32::MAX; self.grid.len()];
        cost[s] = 0;
        let mut buckets: [Vec<usize>; B] = Default::default();
        buckets[0].push(s);
        let mut pending = 1usize;
        let mut c = 0u32;
        while pending > 0 {
            let mut here = std::mem::take(&mut buckets[c as usize % B]);
            pending -= here.len();
            let mut best: Option<usize> = None;
            for &i in &here {
                if cost[i] == c && !heat.hot[i] && best.is_none_or(|b| i < b) {
                    best = Some(i);
                }
            }
            if best.is_some() {
                return best;
            }
            for &i in &here {
                if cost[i] != c {
                    continue;
                }
                for d in 0..8 {
                    if let Some(j) = self.edge(i, d) {
                        let next = c + edge_cost(d);
                        if next < cost[j] {
                            cost[j] = next;
                            buckets[next as usize % B].push(j);
                            pending += 1;
                        }
                    }
                }
            }
            here.clear();
            if buckets[c as usize % B].is_empty() {
                buckets[c as usize % B] = here;
            }
            c += 1;
        }
        None
    }

    /// Each node's least allowed-path cost from `s`; `u32::MAX` if
    /// unreachable. Allowed edges are symmetric, so it is also each node's
    /// cost to `s`.
    fn costs(&self, s: usize) -> Vec<u32> {
        // Dial's algorithm: edge costs are at most 14, so fifteen buckets
        // of equal cost, taken in turn, are a priority queue.
        const B: usize = 15;
        let mut cost = vec![u32::MAX; self.grid.len()];
        cost[s] = 0;
        let mut buckets: [Vec<usize>; B] = Default::default();
        buckets[0].push(s);
        let mut pending = 1usize;
        let mut c = 0u32;
        while pending > 0 {
            let mut here = std::mem::take(&mut buckets[c as usize % B]);
            pending -= here.len();
            for &i in &here {
                if cost[i] != c {
                    continue;
                }
                for d in 0..8 {
                    if let Some(j) = self.edge(i, d) {
                        let next = c + edge_cost(d);
                        if next < cost[j] {
                            cost[j] = next;
                            buckets[next as usize % B].push(j);
                            pending += 1;
                        }
                    }
                }
            }
            here.clear();
            if buckets[c as usize % B].is_empty() {
                buckets[c as usize % B] = here;
            }
            c += 1;
        }
        cost
    }
}

/// The node of `nodes` nearest `p`, the lowest node on a tie.
fn nearest(grid: &Grid, nodes: impl Iterator<Item = usize>, p: Vec2) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for i in nodes {
        let d = grid.point(i).dist(p);
        // Node indices are in node order, so `i < b` is the lower node.
        if best.is_none_or(|(bd, b)| d < bd || (d == bd && i < b)) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

impl Cache {
    fn grid(&mut self, world: &World) -> Grid {
        let size = (world.width.to_bits(), world.height.to_bits());
        match self.grid {
            Some((s, g)) if s == size => g,
            _ => {
                let g = Grid::new(world.width, world.height);
                self.grid = Some((size, g));
                g
            }
        }
    }

    /// The layer for `world`, rebuilt only when its blockers change, and
    /// then from the cached base when only the later blockers changed.
    fn layer(&mut self, grid: &Grid, world: &World, r: f64) -> Arc<Layer> {
        let fresh = !matches!(&self.layer, Some((k, _)) if *k == world.key);
        if fresh {
            let rho = r + CLEARANCE;
            let base_key = &world.key[..world.base_key];
            if !matches!(&self.base, Some((k, _)) if k == base_key) {
                let mut base = Layer::open(grid, world, rho);
                base.apply(grid, &world.blockers[..world.base], rho);
                self.base = Some((base_key.to_vec(), base));
            }
            let mut layer = self.base.as_ref().expect("just built").1.clone();
            layer.apply(grid, &world.blockers[world.base..], rho);
            layer.settle(grid);
            self.layer = Some((world.key.clone(), Arc::new(layer)));
            self.generation += 1;
        }
        Arc::clone(&self.layer.as_ref().expect("just built").1)
    }

    /// The heat map for `world`'s threats. Its generation moves only when
    /// its contents change, so a threat that moves without changing which
    /// nodes and edges are hot keeps every search.
    fn heat(&mut self, grid: &Grid, world: &World) -> Arc<Heat> {
        let key = world.threat_key();
        if !matches!(&self.heat, Some((k, _)) if *k == key) {
            let heat = Heat::build(grid, world);
            if !matches!(&self.heat, Some((_, h)) if **h == heat) {
                self.heat_generation += 1;
            }
            self.heat = Some((key, Arc::new(heat)));
        }
        Arc::clone(&self.heat.as_ref().expect("just built").1)
    }
}

/// Plans one call (§6, §7), with the caches if given.
pub(crate) fn plan(
    me: &Me,
    world: &World,
    d: Vec2,
    escape: bool,
    cache: Option<&mut Cache>,
) -> Planned {
    let r = me.radius;
    let c = me.centre;
    let rc = r + CLEARANCE;
    let go = |aim: Vec2| toward(c, me.heading, me.speed, aim, &me.mover);
    // Direct route (travelling mode only).
    if !escape
        && world.cold_segment(c, d)
        && (world.clear_segment(c, d, rc)
            || (c.dist(d) <= 2.0 * GRID && world.clear_segment(c, d, r)))
    {
        // In travelling mode the centre is cold.
        let arrived = c.dist(d) <= ARRIVE && me.speed == 0.0;
        return Planned {
            command: if arrived { HOLD } else { go(d) },
            route: Route::Direct,
            arrived,
            aim: Some(d),
        };
    }
    let (grid, layer, heat, cache) = match cache {
        Some(cache) => {
            let grid = cache.grid(world);
            let layer = cache.layer(&grid, world, r);
            let heat = cache.heat(&grid, world);
            (grid, layer, heat, Some(cache))
        }
        None => {
            let grid = Grid::new(world.width, world.height);
            let layer = Arc::new(Layer::build(&grid, world, r));
            let heat = Arc::new(Heat::build(&grid, world));
            (grid, layer, heat, None)
        }
    };
    let layer: &Layer = &layer;
    let heat: &Heat = &heat;
    let allowed = Allowed {
        grid: &grid,
        layer,
        heat,
        escape,
    };
    // Start node: free nodes within 2G whose segment from the centre is
    // clear at r; cold, with a cold segment, in travelling mode.
    let window = |v: f64, n: usize| {
        let lo = maths::clamp(
            ((v - 2.0 * GRID - GRID / 2.0) / GRID).floor(),
            0.0,
            n as f64 - 1.0,
        ) as usize;
        let hi = maths::clamp(
            ((v + 2.0 * GRID - GRID / 2.0) / GRID).ceil(),
            0.0,
            n as f64 - 1.0,
        ) as usize;
        lo..=hi
    };
    let candidates = window(c.y, grid.rows)
        .flat_map(|row| window(c.x, grid.columns).map(move |column| row * grid.columns + column));
    let candidates = candidates.filter(|&i| {
        let p = grid.point(i);
        c.dist(p) <= 2.0 * GRID
            && layer.free[i]
            && world.clear_segment(c, p, r)
            && (escape || (!heat.hot[i] && world.cold_segment(c, p)))
    });
    let Some(s) = nearest(&grid, candidates, c) else {
        return Planned {
            command: HOLD,
            route: Route::BoxedIn,
            arrived: false,
            aim: None,
        };
    };
    // Reachable set, target and costs to the target.
    let (target, cost, any_cold) = if escape {
        let search = |s: usize| {
            // R is the nodes with a path from S.
            let from_s = allowed.costs(s);
            let region: Vec<usize> = (0..from_s.len())
                .filter(|&i| from_s[i] != u32::MAX)
                .collect();
            let mut cold: Option<(u32, usize)> = None;
            for &i in &region {
                if !heat.hot[i]
                    && cold.is_none_or(|(bc, b)| from_s[i] < bc || (from_s[i] == bc && i < b))
                {
                    cold = Some((from_s[i], i));
                }
            }
            let target = match cold {
                Some((_, i)) => i,
                None => {
                    let mut best: Option<(f64, usize)> = None;
                    for &i in &region {
                        let far = world.nearest_threat(grid.point(i));
                        if best.is_none_or(|(bf, b)| far > bf || (far == bf && i < b)) {
                            best = Some((far, i));
                        }
                    }
                    best.expect("S is in R").1
                }
            };
            (target, Arc::new(allowed.costs(target)), cold.is_some())
        };
        match cache {
            Some(cache) => {
                // With no cold node the target depends on the threat
                // positions themselves, not only on the heat map.
                let key = (cache.generation, cache.heat_generation, s);
                match &cache.escape {
                    Some((k, (t, cost, true))) if *k == key => (*t, Arc::clone(cost), true),
                    _ => {
                        // The nearest cold node by path cost, ending the
                        // search with the bucket that holds the first; the
                        // whole search only when there is none.
                        let found = match allowed.nearest_cold(s, heat) {
                            Some(t) => {
                                let (cost, _, _) = allowed.search_to(t, s);
                                (t, Arc::new(cost), true)
                            }
                            None => search(s),
                        };
                        cache.escape = Some((key, (found.0, Arc::clone(&found.1), found.2)));
                        found
                    }
                }
            }
            None => search(s),
        }
    } else {
        let (target, cost) = match cache {
            Some(cache) => travel_cached(cache, &allowed, s, d),
            None => {
                let region = allowed.component(s);
                let target = nearest(&grid, region.into_iter(), d).expect("S is in R");
                (target, Arc::new(allowed.costs(target)))
            }
        };
        (target, cost, true)
    };
    // Route: from S, the neighbour minimising edge + cost, in tie order.
    let mut route = vec![grid.point(s)];
    let mut n = s;
    while n != target {
        let mut best: Option<(u32, usize)> = None;
        for d in 0..8 {
            if let Some(m) = allowed.edge(n, d) {
                let v = edge_cost(d).saturating_add(cost[m]);
                if best.is_none_or(|(bv, _)| v < bv) {
                    best = Some((v, m));
                }
            }
        }
        n = best.expect("a node of R short of T has a step toward it").1;
        route.push(grid.point(n));
    }
    // End point.
    let t_point = grid.point(target);
    let appended = !escape
        && d != t_point
        && !world.hot(d)
        && world.clear_segment(t_point, d, r)
        && world.cold_segment(t_point, d);
    if appended {
        route.push(d);
    }
    // Aim point: the longest passing prefix.
    let centre_clear = world.clear_point(c, rc);
    let last = route.len() - 1;
    let mut k = 0;
    for (i, &p) in route.iter().enumerate() {
        let rho = if !centre_clear || i == 0 || (appended && i == last) {
            r
        } else {
            rc
        };
        if !(world.clear_segment(c, p, rho) && (escape || world.cold_segment(c, p))) {
            break;
        }
        k = i;
    }
    let aim = route[k];
    let arrived = k == last && c.dist(aim) <= ARRIVE && me.speed == 0.0 && (!escape || !any_cold);
    Planned {
        command: if arrived { HOLD } else { go(aim) },
        route: Route::Grid {
            target: grid.node(target),
            cost: u64::from(cost[s]),
        },
        arrived,
        aim: Some(aim),
    }
}

/// The travelling-mode target and costs, ending each search as soon as the
/// target and route are determined (§9: implementations may "end a search
/// once the specified target and route are determined").
///
/// The target is the node of `R` nearest `D`, the lowest on a tie: the
/// allowed nodes are taken in that order, and the first whose component
/// holds `S` is it. A search from a candidate that exhausts its component
/// without meeting `S` rules out that whole component. The route from `S`
/// only ever reads `cost(m)` for nodes with `cost(m) ≤ cost(S) + 14` (a
/// neighbour of a node on the way, whose own cost is at most `cost(S)`),
/// so the search from `T` stops once every node up to that cost is
/// settled.
fn travel_cached(
    cache: &mut Cache,
    allowed: &Allowed,
    s: usize,
    d: Vec2,
) -> (usize, Arc<Vec<u32>>) {
    let (generation, heat) = (cache.generation, cache.heat_generation);
    let n = allowed.grid.len();
    let stale = !matches!(&cache.travel, Some(t) if t.generation == generation && t.heat == heat);
    if stale {
        cache.travel = Some(Travel {
            generation,
            heat,
            excluded: vec![false; n],
            searches: Vec::new(),
        });
    }
    let travel = cache.travel.as_mut().expect("just built");
    let dk = (d.x.to_bits(), d.y.to_bits());
    // A search still serves a start node it settled with room to spare:
    // the graph is unchanged, so that start node is in the target's
    // component, and the target is still the node of `R` nearest `D`.
    if let Some((_, t, cost, _)) = travel
        .searches
        .iter()
        .find(|e| e.0 == dk && e.2[s] != u32::MAX && e.2[s].saturating_add(MAX_EDGE) <= e.3)
    {
        return (*t, Arc::clone(cost));
    }
    if travel.searches.len() >= 16 {
        travel.searches.clear();
    }
    // A start node inside an excluded component: that component is `R`.
    if travel.excluded[s] {
        travel.excluded.iter_mut().for_each(|x| *x = false);
    }
    for c in candidates(allowed.grid, d) {
        if !allowed.node(c) || travel.excluded[c] {
            continue;
        }
        let (cost, found, explored) = allowed.search_to(c, s);
        match found {
            Some(limit) => {
                let cost = Arc::new(cost);
                travel.searches.push((dk, c, Arc::clone(&cost), limit));
                return (c, cost);
            }
            None => explored.into_iter().for_each(|i| travel.excluded[i] = true),
        }
    }
    unreachable!("S is allowed, so some candidate's component holds it")
}

/// The most an edge costs.
const MAX_EDGE: u32 = 14;

/// Every node, in increasing distance from `p`, the lowest node on a tie:
/// growing windows of nodes round `p`, each sorted, yielding only the
/// nodes no node outside the window can precede.
fn candidates(grid: &Grid, p: Vec2) -> impl Iterator<Item = usize> + '_ {
    let rows = grid.rows as i64;
    let columns = grid.columns as i64;
    let at = |v: f64, n: i64| (((v - GRID / 2.0) / GRID).round() as i64).clamp(0, n - 1);
    let (r0, c0) = (at(p.y, rows), at(p.x, columns));
    let mut w: i64 = 2;
    let mut done = f64::NEG_INFINITY;
    let mut queue: Vec<(f64, usize)> = Vec::new();
    let mut q = 0usize;
    std::iter::from_fn(move || loop {
        if q < queue.len() {
            q += 1;
            return Some(queue[q - 1].1);
        }
        if done == f64::INFINITY {
            return None;
        }
        // A node outside the window is more than `w` rows or columns from
        // the window's centre node, which is within a node spacing of `p`
        // in each coordinate (or `p` is beyond the last node on that side,
        // where there are none): so more than `(w − 1)·G` from `p`.
        let whole = r0 - w <= 0 && c0 - w <= 0 && r0 + w >= rows - 1 && c0 + w >= columns - 1;
        let bound = if whole {
            f64::INFINITY
        } else {
            (w as f64 - 1.0) * GRID
        };
        let mut next: Vec<(f64, usize)> = Vec::new();
        for r in (r0 - w).max(0)..=(r0 + w).min(rows - 1) {
            for c in (c0 - w).max(0)..=(c0 + w).min(columns - 1) {
                let i = (r * columns + c) as usize;
                let d = grid.point(i).dist(p);
                if d > done && d <= bound {
                    next.push((d, i));
                }
            }
        }
        next.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        queue = next;
        q = 0;
        done = bound;
        w *= 2;
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tests::world;

    /// The heat map is the exact evaluation of `World::hot` and
    /// `World::cold_segment` for every node and edge.
    #[test]
    fn the_heat_map_is_exact() {
        let grid = Grid::new(400.0, 300.0);
        let mut w = world(400.0, 300.0, Vec::new());
        // Threats on and off the lattice, one placing nodes at exactly
        // 160 m, one outside the field.
        w.threats = vec![
            Vec2::new(5.0, 145.0),
            Vec2::new(333.3, 250.7),
            Vec2::new(410.0, 290.0),
        ];
        let heat = Heat::build(&grid, &w);
        let mut hot = 0;
        for i in 0..grid.len() {
            let p = grid.point(i);
            assert_eq!(heat.hot[i], w.hot(p), "{p:?}");
            hot += usize::from(heat.hot[i]);
            for d in 0..8 {
                if let Some(j) = grid.neighbour(i, d) {
                    let cold = heat.cold[i] & (1 << d) != 0;
                    assert_eq!(cold, w.cold_segment(p, grid.point(j)), "{p:?} {d}");
                }
            }
        }
        assert!(hot > 100 && hot < grid.len());
        // (165, 145) is exactly 160 m from (5, 145): cold.
        let i = grid.len() / grid.rows * 14 + 16;
        assert_eq!(grid.point(i), Vec2::new(165.0, 145.0));
        assert!(!heat.hot[i]);
    }

    /// Candidates come in increasing distance, the lowest node on a tie,
    /// every node once, from inside and outside the lattice.
    #[test]
    fn candidates_are_in_distance_then_node_order() {
        let grid = Grid::new(300.0, 200.0);
        for p in [
            Vec2::new(150.0, 100.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(299.0, 3.0),
            Vec2::new(55.0, 55.0),
        ] {
            let got: Vec<usize> = candidates(&grid, p).collect();
            let mut want: Vec<usize> = (0..grid.len()).collect();
            want.sort_by(|&a, &b| {
                grid.point(a)
                    .dist(p)
                    .total_cmp(&grid.point(b).dist(p))
                    .then(a.cmp(&b))
            });
            assert_eq!(got, want, "{p:?}");
        }
    }
}
