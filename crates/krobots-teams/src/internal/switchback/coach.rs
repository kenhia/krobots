//! The captain controls the approach, concentration and relief. No order
//! names a shot. Each unit still chooses a clear firing lane each tick.

use super::{
    cells, centre, inside, live, normal, priority, shot, side, unit, RESERVE, SEARCH, STAGE,
};
use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::maths;
use krobots_api::orders::{mode, Order, Target, UnitOrder};
use krobots_api::program::{Coach, CoachView, FriendStatus};
use krobots_api::random::Draws;
use krobots_api::sensing::{ContactId, Observation, UnitState};
use krobots_api::unit::UnitKind;

pub(super) struct Captain {
    wing: Vec<usize>,
    resting: Vec<bool>,
    // Which wing searches which side, and when it should move on.
    sector: [u32; 2],
    focus: Option<ContactId>,
    until: u32,
    lead: usize,
}

impl Captain {
    pub fn new(count: usize) -> Self {
        Self {
            wing: (0..count).map(|i| i % 2).collect(),
            resting: vec![false; count],
            sector: [0, 1],
            focus: None,
            until: 0,
            lead: 0,
        }
    }

    // Use the mean of the active Lookouts to anchor the runners. If one
    // wing loses its eyes, attach it to the surviving wing. Rejoin after
    // reboot, or if a separated unit catches up with its original group.
    fn regroup(&mut self, v: &CoachView) -> [Vec2; 2] {
        let home = v.arena.gate.centre();
        let mut eyes = [Vec2::default(); 2];
        let mut n = [0u32; 2];
        for (i, f) in v.team.iter().enumerate() {
            if let FriendStatus::Active { pos, energy, .. } = f.status {
                if v.roster[i].spec.size == SizeClass::M {
                    eyes[i % 2] = eyes[i % 2] + pos;
                    n[i % 2] += 1;
                } else {
                    self.resting[i] = recover(energy, self.resting[i]);
                }
            }
        }
        let mut groups = [home; 2];
        for g in 0..2 {
            if n[g] > 0 {
                groups[g] = eyes[g] * (1.0 / f64::from(n[g]));
            }
        }
        for (i, f) in v.team.iter().enumerate() {
            let g = i % 2;
            let other = 1 - g;
            let pos = match f.status {
                FriendStatus::Active { pos, .. } => pos,
                _ => f.pad,
            };
            let separated = pos.dist(groups[g]) > 270.0 && pos.dist(groups[other]) < 130.0;
            self.wing[i] = if i == RESERVE {
                self.lead
            } else if n[other] > 0 && (n[g] == 0 || separated) {
                other
            } else {
                g
            };
        }
        groups
    }

    fn choose<'a>(&self, v: &'a CoachView) -> Option<&'a Observation> {
        // Weight a target by how many guns can bear on it soon. Use
        // the firing team's loadouts, never the enemy's.
        let value = |o: &Observation| {
            let mut score = priority(o.size) - f64::from(v.tick - o.tick) * 2.0;
            if o.state == UnitState::Stunned {
                score -= 190.0;
            }
            if Some(o.contact) == self.focus {
                score += if v.tick < self.until { 135.0 } else { 35.0 };
            }
            for (i, f) in v.team.iter().enumerate() {
                if let FriendStatus::Active { pos, .. } = f.status {
                    if self.resting[i] {
                        continue;
                    }
                    let d = pos.dist(o.pos);
                    let (range, guns) = if v.roster[i].spec.size == SizeClass::M {
                        (220.0, 1.0)
                    } else {
                        (150.0, 2.0)
                    };
                    score += guns * maths::clamp((range + 95.0 - d) * 0.33, 0.0, 43.0);
                }
            }
            score
        };
        v.picture
            .contacts
            .iter()
            .filter(|o| live(o) && v.tick - o.tick <= 65)
            .map(|o| (o, value(o)))
            .max_by(|(a, x), (b, y)| x.total_cmp(y).then(b.contact.cmp(&a.contact)))
            .map(|(o, _)| o)
    }

    fn search(&mut self, v: &CoachView, groups: [Vec2; 2]) -> [Vec2; 2] {
        let a = v.arena;
        let forward = Vec2::from_heading(a.inward);
        let across = normal(forward);
        let span = maths::min(a.width, a.height);
        let mut goals = [centre(a); 2];
        let mut first_cell = None;
        for g in 0..2 {
            let lane = |s: u32| {
                let depth = [0.02, 0.30, -0.13, 0.18][(s / 2 % 4) as usize];
                inside(
                    a,
                    centre(a)
                        + across * (span * 0.15 * side(s as usize))
                        + forward * (span * depth),
                )
            };
            if groups[g].dist(lane(self.sector[g])) < 85.0
                || (v.tick > 0 && v.tick.is_multiple_of(440))
            {
                self.sector[g] += 2;
            }
            let mut dest = lane(self.sector[g]);
            // The two wings investigate different cells if there is a
            // choice. A more recent shot is worth sending both after.
            let cost = |p: Vec2| {
                let repeat = if Some(p) == first_cell { 2000.0 } else { 0.0 };
                p.dist(groups[g]) + 0.35 * p.dist(dest) + repeat
            };
            if let Some(p) = cells(v.picture, a).min_by(|x, y| cost(*x).total_cmp(&cost(*y))) {
                dest = p;
                first_cell = Some(p);
                // Search across the cell instead of parking in the centre.
                if groups[g].dist(p) < 112.0 {
                    dest = inside(
                        a,
                        p + Vec2::from_heading(
                            f64::from(v.tick / 100) * std::f64::consts::FRAC_PI_2 + side(g),
                        ) * 112.0,
                    );
                }
            }
            goals[g] = shot(v.picture, v.tick, groups[g], 145).unwrap_or(dest);
        }
        goals
    }
}

fn recover(energy: f64, resting: bool) -> bool {
    energy < if resting { 60.0 } else { 22.0 }
}

impl Coach for Captain {
    fn orders(&mut self, v: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        if v.tick == 0 && draws.next_u64() & 1 != 0 {
            self.sector.swap(0, 1);
        }
        let groups = self.regroup(v);
        let search = self.search(v, groups);
        let target = self.choose(v);
        if let Some(o) = target {
            if self.focus != Some(o.contact) || v.tick >= self.until {
                self.lead = usize::from(groups[1].dist(o.pos) < groups[0].dist(o.pos));
                self.until = v.tick + 100;
            }
            self.focus = Some(o.contact);
        } else {
            self.focus = None;
        }
        if let Some(g) = self.wing.get_mut(RESERVE) {
            *g = self.lead;
        }

        for (i, slot) in slots.iter_mut().enumerate() {
            if matches!(v.team[i].status, FriendStatus::Disabled { .. })
                || v.roster[i].spec.kind == UnitKind::Scout
            {
                continue;
            }
            let g = self.wing[i];
            let pos = match v.team[i].status {
                FriendStatus::Active { pos, .. } => pos,
                _ => v.team[i].pad,
            };
            let runner = v.roster[i].spec.size == SizeClass::S;
            let flank = side(self.sector[g] as usize);
            let offset = side(i / 4) * 22.0;
            let advance = unit(search[g] - groups[g]);
            let mut plan = UnitOrder::new(SEARCH, search[g] + normal(advance) * offset);
            if i == RESERVE {
                plan.waypoint = groups[g] - advance * 52.0;
            }
            if let Some(o) = target {
                let axis = unit(o.pos - groups[g]);
                let travel = pos.dist(o.pos);
                let energy = match v.team[i].status {
                    FriendStatus::Active { energy, .. } => energy,
                    _ => 0.0,
                };
                // Price the sprint to our first firing position, with
                // enough left for a twin volley and an exit. Release the
                // distant wing only when it can join this commitment.
                let eta = maths::max(0.0, travel - 135.0) / v.roster[i].spec.top_speed;
                let rush = energy >= 36.0 + 0.62 * eta
                    && eta <= f64::from(self.until - v.tick)
                    && o.size != SizeClass::XS
                    && o.state != UnitState::Stunned;
                let stage = runner && travel > 160.0 && !rush;
                let flank_m = if g == self.lead { 20.0 } else { 51.0 };
                plan.mode = if stage { STAGE } else { mode::ATTACK };
                plan.target = Some(Target::Enemy(o.contact));
                plan.waypoint = o.pos - axis * (if stage { 150.0 } else { 45.0 })
                    + normal(axis) * (flank * flank_m + offset);
            }
            if runner && self.resting[i] {
                let danger = target.map_or(search[g], |o| o.pos);
                let fallback = if groups[g].dist(pos) > 270.0 {
                    pos
                } else {
                    groups[g]
                };
                plan.mode = mode::RETREAT;
                plan.waypoint = fallback + unit(fallback - danger) * 83.0;
            }
            plan.waypoint = inside(v.arena, plan.waypoint);
            // The opening leg persists for 360 ticks. Tactical commitments
            // expire after two missed calls. Leave identical search orders
            // alone until the last coach period of their lease.
            let lifetime = if plan.mode == SEARCH { 360 } else { 40 };
            plan.data = [v.tick + lifetime, 0, self.until, u32::from(flank > 0.0)];
            if let Order::Unit(old) = v.orders[i] {
                if old.mode == SEARCH
                    && old.data[0] > v.tick + 20
                    && plan.mode == SEARCH
                    && old.waypoint.dist(plan.waypoint) < 12.0
                    && old.data[3] == plan.data[3]
                {
                    continue;
                }
            }
            let order = Order::Unit(plan);
            if v.orders[i] != order {
                *slot = Some(order);
            }
        }
    }

    fn replay_state(&self) -> Vec<u64> {
        let mut state = vec![
            self.sector[0] as u64,
            self.sector[1] as u64,
            self.focus.map_or(0, |c| 1 + u64::from(c.0)),
            self.until as u64,
            self.lead as u64,
        ];
        state.extend(
            self.wing
                .iter()
                .zip(&self.resting)
                .map(|(&g, &r)| g as u64 * 2 + u64::from(r)),
        );
        state
    }
}
