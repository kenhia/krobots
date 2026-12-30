use super::{bound, quarry, search, side, unit};
use krobots_api::geom::Vec2;
use krobots_api::orders::{mode, Order, ScoutOrder, Target, UnitOrder};
use krobots_api::program::{Coach, CoachView, FriendStatus};
use krobots_api::random::Draws;
use krobots_api::unit::UnitKind;

pub(super) struct Signal;

impl Coach for Signal {
    fn orders(&mut self, v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws) {
        let mut sum = Vec2::default();
        let mut n = 0;
        for f in v.team {
            if !v.roster[f.roster_index].spec.emitters.is_empty() {
                if let FriendStatus::Active { pos, .. } = f.status {
                    sum = sum + pos;
                    n += 1;
                }
            }
        }
        let here = if n == 0 {
            v.arena.gate.centre()
        } else {
            sum * (1. / n as f64)
        };
        let mark = quarry(v.picture, v.tick, here);
        let goal = mark.map_or_else(|| search(v.picture, v.arena, v.tick, here), |o| o.pos);
        let axis = if here.dist(goal) > 1. {
            unit(goal - here)
        } else {
            Vec2::from_heading(v.arena.inward)
        };
        let cross = side(axis);
        let mut scout = 0;
        let mut gun = 0;
        for (slot, entry) in slots.iter_mut().zip(v.roster) {
            if entry.spec.kind == UnitKind::Scout {
                // Two wide spotters. A third scouts the far side of the mark.
                let lane = [-1., 1., 0.][scout % 3];
                scout += 1;
                let p = if mark.is_some() {
                    if lane == 0. {
                        goal + axis * 175.
                    } else {
                        goal - axis * 65. + cross * (lane * 160.)
                    }
                } else {
                    goal + axis * 105. + cross * (lane * 205.)
                };
                *slot = Some(Order::Scout(ScoutOrder::go_to(bound(v.arena, p))));
                continue;
            }
            let lane = [-1.1, -0.38, 0.38, 1.1][gun % 4];
            gun += 1;
            let (m, p) = if let Some(o) = mark {
                let retreat = here.dist(goal) < 220. && o.state.senses();
                // Keepers forward, Lamps wide enough for crossing shots.
                let back = if entry.spec.emitters.len() == 1 {
                    145.
                } else {
                    235.
                };
                let back = if o.state.senses() { back } else { 120. };
                (
                    if retreat { mode::RETREAT } else { mode::ATTACK },
                    goal - axis * back + cross * (lane * 96.),
                )
            } else {
                (mode::SCOUT, goal + cross * (lane * 100.))
            };
            let mut order = UnitOrder::new(m, bound(v.arena, p));
            order.target = mark.map(|o| Target::Enemy(o.contact));
            order.data[0] = v.tick;
            *slot = Some(Order::Unit(order));
        }
    }
}
