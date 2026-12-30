//! Getting there: a path over a coarse grid around the obstacle blocks the
//! team has discovered and its own pads that are still to open.

use super::sight::{heading, Sight};
use krobots_api::clearance::{block_dist_to_point, block_dist_to_segment};
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::helpers::signed_turn;
use krobots_api::maths;
use krobots_api::movement::MoveCommand;
use krobots_api::program::{FriendStatus, View};
use krobots_api::random::Draws;
use krobots_api::sensing::{cell_square, BlockShape, Cell};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Grid spacing, m.
const STEP: f64 = 20.0;
/// Clearance beyond the unit's own radius, m.
const CLEAR: f64 = 3.0;
/// A path is worked out again after this many ticks.
const STALE: u32 = 30;
/// Ticks at near-zero speed before a unit that means to move is stuck.
const STUCK_TICKS: u32 = 8;
/// Ticks it then backs out for.
const ESCAPE_TICKS: u32 = 14;

/// One unit's route and what it needs to get unstuck.
#[derive(Clone, Debug, Default)]
pub(super) struct Nav {
    goal: Vec2,
    next: Vec2,
    planned: Option<u32>,
    stuck: u32,
    escape: u32,
    left: bool,
}

/// What a unit of one size must keep clear of.
struct Ground<'a> {
    blocks: Vec<(Cell, &'a BlockShape)>,
    pads: Vec<Vec2>,
    clear: f64,
    pad_clear: f64,
}

impl<'a> Ground<'a> {
    fn new(view: &View<'a>) -> Self {
        let r = view.spec.radius;
        Self {
            blocks: view
                .picture
                .obstacles
                .iter()
                .flat_map(|o| o.blocks.iter().map(|(c, s)| (*c, s)))
                .collect(),
            pads: view
                .team
                .iter()
                .filter(|t| matches!(t.status, FriendStatus::Waiting { .. }))
                .map(|t| t.pad)
                .collect(),
            clear: r + CLEAR,
            pad_clear: r + CLEAR + view.mechanics.params.launch_pad_radius,
        }
    }

    /// Whether the straight line from `a` to `b` is clear.
    fn open(&self, a: Vec2, b: Vec2) -> bool {
        let far = |c: Cell| {
            let q = cell_square(c);
            maths::max(a.x, b.x) < q.min.x - self.clear
                || maths::min(a.x, b.x) > q.max.x + self.clear
                || maths::max(a.y, b.y) < q.min.y - self.clear
                || maths::min(a.y, b.y) > q.max.y + self.clear
        };
        self.blocks
            .iter()
            .all(|(c, s)| far(*c) || block_dist_to_segment(*c, s, a, b) >= self.clear)
            && self
                .pads
                .iter()
                .all(|p| point_segment_dist(*p, a, b) >= self.pad_clear)
    }
}

/// The first point to drive to on the way from `from` to `goal`.
fn first_leg(view: &View, from: Vec2, goal: Vec2) -> Vec2 {
    let ground = Ground::new(view);
    if ground.open(from, goal) {
        return goal;
    }
    let cols = (view.arena.width / STEP).ceil() as i32;
    let rows = (view.arena.height / STEP).ceil() as i32;
    let centre =
        |i: i32, j: i32| Vec2::new((f64::from(i) + 0.5) * STEP, (f64::from(j) + 0.5) * STEP);
    let at = |i: i32, j: i32| (j * cols + i) as usize;
    let cell = |p: Vec2| {
        (
            ((p.x / STEP).floor() as i32).clamp(0, cols - 1),
            ((p.y / STEP).floor() as i32).clamp(0, rows - 1),
        )
    };
    let mut shut = vec![false; (cols * rows) as usize];
    for (c, s) in &ground.blocks {
        let q = cell_square(*c);
        let grow = Vec2::new(ground.clear, ground.clear);
        let (i0, j0) = cell(q.min - grow);
        let (i1, j1) = cell(q.max + grow);
        for j in j0..=j1 {
            for i in i0..=i1 {
                let k = at(i, j);
                shut[k] = shut[k] || block_dist_to_point(*c, s, centre(i, j)) < ground.clear;
            }
        }
    }
    for p in &ground.pads {
        let (i0, j0) = cell(*p - Vec2::new(ground.pad_clear, ground.pad_clear));
        let (i1, j1) = cell(*p + Vec2::new(ground.pad_clear, ground.pad_clear));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let k = at(i, j);
                shut[k] = shut[k] || centre(i, j).dist(*p) < ground.pad_clear;
            }
        }
    }
    // Dijkstra from the start; the end is the goal's node, or the reached
    // node nearest the goal if that one cannot be reached. Ties go to the
    // lower node number, so the route is the same everywhere.
    let (si, sj) = cell(from);
    let (gi, gj) = cell(goal);
    let mut cost = vec![u32::MAX; shut.len()];
    let mut back = vec![usize::MAX; shut.len()];
    let mut queue = BinaryHeap::new();
    cost[at(si, sj)] = 0;
    queue.push(Reverse((0u32, at(si, sj))));
    let mut end = (at(si, sj), f64::INFINITY);
    while let Some(Reverse((c, k))) = queue.pop() {
        if c > cost[k] {
            continue;
        }
        let (i, j) = (k as i32 % cols, k as i32 / cols);
        let d = centre(i, j).dist(goal);
        if d < end.1 {
            end = (k, d);
        }
        if (i, j) == (gi, gj) {
            end = (k, 0.0);
            break;
        }
        for (di, dj) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            let (ni, nj) = (i + di, j + dj);
            if ni < 0 || nj < 0 || ni >= cols || nj >= rows || shut[at(ni, nj)] {
                continue;
            }
            let slant = di != 0 && dj != 0;
            if slant && (shut[at(i, nj)] || shut[at(ni, j)]) {
                continue;
            }
            let (n, nc) = (at(ni, nj), c + if slant { 14 } else { 10 });
            if nc < cost[n] {
                cost[n] = nc;
                back[n] = k;
                queue.push(Reverse((nc, n)));
            }
        }
    }
    let mut path = vec![end.0];
    while back[path[path.len() - 1]] != usize::MAX {
        path.push(back[path[path.len() - 1]]);
    }
    path.reverse();
    let points = path
        .iter()
        .skip(1)
        .map(|&k| centre(k as i32 % cols, k as i32 / cols));
    let mut leg = None;
    for p in points {
        if leg.is_none() || ground.open(from, p) {
            leg = Some(p);
        } else {
            break;
        }
    }
    leg.unwrap_or(goal)
}

impl Nav {
    /// Everything here changes what the unit does next.
    pub(super) fn words(&self) -> Vec<u64> {
        vec![
            self.goal.x.to_bits(),
            self.goal.y.to_bits(),
            self.next.x.to_bits(),
            self.next.y.to_bits(),
            self.planned.map_or(0, |t| u64::from(t) + 1),
            u64::from(self.stuck),
            u64::from(self.escape),
            u64::from(self.left),
        ]
    }

    /// Standing still on purpose is not being stuck.
    pub(super) fn rest(&mut self) {
        self.stuck = 0;
    }

    /// Drives towards `goal` at up to `pace` (a fraction of top speed),
    /// round what is known to be in the way.
    pub(super) fn drive(
        &mut self,
        view: &View,
        goal: Vec2,
        pace: f64,
        draws: &mut dyn Draws,
    ) -> MoveCommand {
        let (me, spec) = (view.me, view.spec);
        if self.escape > 0 {
            self.escape -= 1;
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: if self.left {
                    spec.turn_rate
                } else {
                    -spec.turn_rate
                },
            };
        }
        if me.speed.abs() < 0.05 && !me.protected {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        if self.stuck >= STUCK_TICKS {
            self.stuck = 0;
            self.escape = ESCAPE_TICKS;
            self.left = draws.unit_f64() < 0.5;
            self.planned = None;
        }
        let stale = match self.planned {
            None => true,
            Some(t) => {
                view.tick - t >= STALE
                    || self.goal.dist(goal) > STEP
                    || (self.next.dist(me.pos) < STEP / 2.0 && self.next != self.goal)
            }
        };
        if stale {
            self.goal = goal;
            self.next = first_leg(view, me.pos, goal);
            self.planned = Some(view.tick);
        }
        let aim = self.next + self.swerve(view);
        let turn = signed_turn(me.heading, heading(me.pos, aim, me.heading));
        let speed = if turn.abs() > 1.0 { 0.3 } else { 1.0 };
        MoveCommand {
            target_speed: spec.top_speed * speed * pace,
            turn,
        }
    }

    /// A sidestep, to the right, from a friend close ahead. Both turn the
    /// same way, so two that meet pass each other.
    fn swerve(&self, view: &View) -> Vec2 {
        let me = view.me;
        let ahead = Vec2::from_heading(me.heading);
        let near = Sight::from(view).team.iter().any(|r| match r.status {
            FriendStatus::Active { pos, .. } if r.roster_index != me.roster_index => {
                let d = pos - me.pos;
                let gap = view.spec.radius + view.roster[r.roster_index].spec.radius;
                d.dot(ahead) > 0.0
                    && d.dot(ahead) < gap + 25.0
                    && d.cross(ahead).abs() < gap + 2.0
                    && self.next.dist(me.pos) > d.len()
            }
            _ => false,
        });
        if near {
            // On screen, y grows downward: this is a quarter turn clockwise.
            let right = Vec2::new(-ahead.y, ahead.x);
            right * self.next.dist(me.pos)
        } else {
            Vec2::default()
        }
    }
}
