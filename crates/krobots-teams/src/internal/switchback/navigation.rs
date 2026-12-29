//! Local pathfinding from discovered geometry only. A 20 m grid gives a
//! detour round long walls. Cut back to a straight line as soon as the
//! actual observed shapes allow it. Moving bodies are handled by the pilot.

use super::{inside, unit};
use krobots_api::clearance::BlockRegion;
use krobots_api::geom::Vec2;
use krobots_api::program::Arena;
use krobots_api::sensing::{cell_square, Picture};
use std::collections::VecDeque;

const STEP: f64 = 20.0;

#[derive(Default)]
pub(super) struct Chart {
    // Discoveries are permanent and published blocks never change. The
    // count is thus a sufficient invalidation key within one controller.
    blocks: Vec<(Vec2, BlockRegion)>,
    width: usize,
    height: usize,
    blocked: Vec<bool>,
    // Reverse flood, keyed by map revision and destination cell.
    goal: Option<usize>,
    next: Vec<usize>,
}

impl Chart {
    pub fn survey(&mut self, picture: &Picture, a: &Arena, radius: f64) {
        let count: usize = picture.obstacles.iter().map(|o| o.blocks.len()).sum();
        if self.width != 0 && count == self.blocks.len() {
            return;
        }
        self.blocks = picture
            .obstacles
            .iter()
            .flat_map(|o| &o.blocks)
            .map(|(c, s)| (cell_square(*c).centre(), BlockRegion::of(*c, s)))
            .collect();
        self.width = ((a.width / STEP) as usize).max(1);
        self.height = ((a.height / STEP) as usize).max(1);
        self.goal = None;
        self.blocked = vec![false; self.width * self.height];
        for (mid, region) in &self.blocks {
            let (x, y) = ((mid.x / STEP) as i32, (mid.y / STEP) as i32);
            for j in (y - 3).max(0)..=(y + 3).min(self.height as i32 - 1) {
                for i in (x - 3).max(0)..=(x + 3).min(self.width as i32 - 1) {
                    let n = j as usize * self.width + i as usize;
                    if region.dist_to_point(self.point(n)) < radius + 7.0 {
                        self.blocked[n] = true;
                    }
                }
            }
        }
    }

    pub fn clear(&self, a: Vec2, b: Vec2, margin: f64) -> bool {
        // A clipped block is inside the 29 m circle about its cell centre.
        let d = b - a;
        let reach = margin + 29.0;
        let cross_limit = reach * d.len();
        self.blocks.iter().all(|(mid, region)| {
            let q = *mid - a;
            (q.x.abs() > reach && q.x.signum() * (mid.x - b.x) > reach)
                || (q.y.abs() > reach && q.y.signum() * (mid.y - b.y) > reach)
                || q.cross(d).abs() > cross_limit
                || region.dist_to_segment(a, b) >= margin
        })
    }

    fn point(&self, n: usize) -> Vec2 {
        Vec2::new((n % self.width) as f64 + 0.5, (n / self.width) as f64 + 0.5) * STEP
    }

    fn index(&self, p: Vec2) -> usize {
        let x = ((p.x / STEP) as usize).min(self.width - 1);
        let y = ((p.y / STEP) as usize).min(self.height - 1);
        y * self.width + x
    }

    fn nearest(&self, p: Vec2, reachable: bool) -> Option<usize> {
        let ok = |i: usize| !self.blocked[i] && (!reachable || self.next[i] != usize::MAX);
        let at = self.index(p);
        if ok(at) {
            return Some(at);
        }
        // In particular a broadcast centre may be inside a wall.
        (0..self.blocked.len()).filter(|&i| ok(i)).min_by(|&i, &j| {
            let delta = |n| {
                let v = self.point(n) - p;
                v.dot(v)
            };
            delta(i).total_cmp(&delta(j)).then(i.cmp(&j))
        })
    }

    fn flood(&mut self, goal: usize) {
        self.next = vec![usize::MAX; self.blocked.len()];
        self.next[goal] = goal;
        let mut queue = VecDeque::from([goal]);
        while let Some(i) = queue.pop_front() {
            let (x, y) = (i % self.width, i / self.width);
            for n in [
                (x > 0).then(|| i - 1),
                (x + 1 < self.width).then_some(i + 1),
                (y > 0).then(|| i - self.width),
                (y + 1 < self.height).then_some(i + self.width),
            ]
            .into_iter()
            .flatten()
            {
                if !self.blocked[n] && self.next[n] == usize::MAX {
                    self.next[n] = i;
                    queue.push_back(n);
                }
            }
        }
    }

    pub fn steer(&mut self, a: &Arena, here: Vec2, dest: Vec2, r: f64) -> Vec2 {
        let dest = inside(a, dest);
        // Ignore a small amount of extra clearance at the start in case
        // the unit is already alongside a wall.
        let start = here + unit(dest - here) * 2.0;
        if self.clear(start, dest, r + 0.5) {
            return dest;
        }
        let cell = self.index(dest);
        if self.goal != Some(cell) {
            let Some(goal) = self.nearest(self.point(cell), false) else {
                return dest;
            };
            self.flood(goal);
            self.goal = Some(cell);
        }
        let Some(mut n) = self.nearest(here, true) else {
            return dest;
        };
        let mut aim = self.point(n);
        for _ in 0..7 {
            if n == self.next[n] {
                break;
            }
            n = self.next[n];
            let q = self.point(n);
            if self.clear(here, q, r + 2.0) {
                aim = q;
            }
        }
        aim
    }
}
