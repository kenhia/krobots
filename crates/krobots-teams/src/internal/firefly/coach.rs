use super::{across, direction, inside, mortar, quarry, search};
use krobots_api::geom::Vec2;
use krobots_api::orders::{mode, Order, ScoutOrder, Target, UnitOrder};
use krobots_api::program::{Coach, CoachView, FriendStatus};
use krobots_api::random::Draws;
use krobots_api::unit::UnitKind;

pub(super) struct Conductor;

impl Coach for Conductor {
    fn orders(&mut self, v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws) {
        let mut centre = Vec2::default();
        let mut count = 0;
        for (friend, entry) in v.team.iter().zip(v.roster) {
            if let FriendStatus::Active { pos, .. } = friend.status {
                if !entry.spec.emitters.is_empty() && !mortar(&entry.spec) {
                    centre = centre + pos;
                    count += 1;
                }
            }
        }
        let home = v.arena.gate.centre();
        centre = if count == 0 {
            home
        } else {
            centre * (1. / f64::from(count))
        };
        let prey = quarry(v.picture, v.tick, centre);
        let focus = prey.map_or_else(
            || search(v.picture, v.tick, v.arena, centre),
            |c| c.pos + c.velocity * 6.,
        );
        let axis = direction(focus - centre);
        let side = across(axis);
        let mut scout = 0;
        for (i, slot) in slots.iter_mut().enumerate() {
            let spec = &v.roster[i].spec;
            let order = if spec.kind == UnitKind::Scout {
                // Three arcs plus a central scout. On contact the scouts
                // sweep the edges of the fight, keeping the centre open.
                let lane = [0., -1., 1., -2., 2., -3., 3.][scout % 7];
                scout += 1;
                let p = if prey.is_some() {
                    focus + side * (lane * 54.) - axis * 72.
                } else {
                    focus + side * (lane * 105.)
                };
                Order::Scout(ScoutOrder::go_to(inside(v.arena, p)))
            } else {
                let sign = if i % 2 == 0 { -1. } else { 1. };
                let lane = sign * (0.5 + (i / 2 % 5) as f64);
                let (mode, point) = if mortar(spec) {
                    (
                        mode::ATTACK,
                        if prey.is_some() {
                            focus - axis * 265.
                        } else {
                            centre + axis * 65.
                        },
                    )
                } else if spec.top_speed > 2.5 {
                    // The runners wait one wave behind the slow beams,
                    // then take opposite sides of the first sighting.
                    if prey.is_none() && v.tick < 360 {
                        (mode::ESCORT, centre - axis * 45. + side * (sign * 95.))
                    } else {
                        (mode::ATTACK, focus + side * (sign * 115.) + axis * 35.)
                    }
                } else {
                    (
                        mode::ATTACK,
                        focus + side * (lane * if prey.is_some() { 15. } else { 33. }),
                    )
                };
                let mut unit = UnitOrder::new(mode, inside(v.arena, point));
                unit.target = prey.map(|c| Target::Enemy(c.contact));
                unit.data[0] = v.tick;
                Order::Unit(unit)
            };
            if order != v.orders[i] {
                *slot = Some(order);
            }
        }
    }
}
