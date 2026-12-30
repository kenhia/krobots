use super::{across, direction, mortar, quarry, search, weapons::Gunner};
use krobots_api::clearance::BlockRegion;
use krobots_api::geom::Vec2;
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::maths;
use krobots_api::movement::MoveCommand;
use krobots_api::orders::{mode, Order};
use krobots_api::program::{Controller, FireRequest, FriendStatus, View};
use krobots_api::random::Draws;
use krobots_api::sensing::cell_square;

#[derive(Default)]
pub(super) struct Pilot {
    gunner: Gunner,
    origin: Vec2,
}

fn destination(v: &View) -> Vec2 {
    let me = v.me.pos;
    let order = match v.order {
        Order::Unit(o)
            if o.mode != mode::HOLD && v.tick - o.data[0] <= v.mechanics.params.coach_period =>
        {
            Some(o)
        }
        _ => None,
    };
    let prey = quarry(v.picture, v.tick, me);
    if let Some(c) = prey {
        let delta = c.pos - me;
        let axis = direction(delta);
        let d = delta.len();
        let sign = if v.me.roster_index.is_multiple_of(2) {
            -1.
        } else {
            1.
        };
        let lateral = across(axis) * sign;
        if mortar(v.spec) {
            // Keep a minimum range even if a target closes on the pack.
            return c.pos - axis * 260. + lateral * 65.;
        }
        if d < 145. {
            // Cross the line of sight while firing. Opposite handedness
            // splits consecutive arrivals instead of forming a single file.
            return c.pos - axis * 65. + lateral * 70.;
        }
        if order.is_none() || (d < 220. && v.spec.top_speed <= 2.5) {
            return c.pos + lateral * 35.;
        }
    }
    if let Some(o) = order {
        return o.waypoint;
    }
    search(v.picture, v.tick, v.arena, me)
}

fn steering(v: &View) -> MoveCommand {
    let me = v.me.pos;
    let dest = destination(v);
    let mut desired = direction(dest - me);
    // A distant flash may mean a lob is coming. A straight charge
    // gives the other team an easy lead. Cross the predicted line
    // in staggered waves without waiting to learn who was targeted.
    if !mortar(v.spec)
        && v.picture
            .reveals
            .iter()
            .rev()
            .take_while(|r| v.tick - r.tick <= 40)
            .any(|r| me.dist(r.pos) > 155.)
    {
        let phase = (v.tick + 13 * v.me.roster_index as u32) / 24;
        let bend = if phase.is_multiple_of(2) { 0.82 } else { -0.82 };
        desired = direction(desired + across(desired) * bend);
    }
    for f in v.team {
        if f.roster_index == v.me.roster_index {
            continue;
        }
        if let FriendStatus::Active { pos, velocity, .. } = f.status {
            let delta = me - (pos + velocity * 3.);
            let d = delta.len();
            if d < 32. {
                desired = desired + direction(delta) * ((32. - d) / 16.);
            }
        }
    }
    let wanted = heading_to(me, me + desired).unwrap_or(v.me.heading);
    let ahead = 42.;
    let blocks: Vec<_> = v
        .picture
        .obstacles
        .iter()
        .flat_map(|o| &o.blocks)
        .filter(|(cell, _)| cell_square(*cell).dist_to_point(me) <= ahead + v.spec.radius)
        .map(|(cell, shape)| BlockRegion::of(*cell, shape))
        .collect();
    let clear = |angle| {
        let end = me + Vec2::from_heading(angle) * ahead;
        let r = v.spec.radius;
        end.x >= r
            && end.y >= r
            && end.x <= v.arena.width - r
            && end.y <= v.arena.height - r
            && blocks
                .iter()
                .all(|b| b.dist_to_segment(me, end) >= r - 1e-7)
    };
    let mut goal = wanted;
    if !clear(wanted) {
        // Look to both sides. Prefer the smaller turn from our present
        // heading so we keep sliding round a corner instead of dithering.
        let mut best = f64::INFINITY;
        for i in 1..=12 {
            for side in [-1., 1.] {
                let offset = f64::from(i) * 0.26;
                let angle = wanted + side * offset;
                let cost = offset + 0.65 * signed_turn(v.me.heading, angle).abs();
                if cost < best && clear(angle) {
                    goal = angle;
                    best = cost;
                }
            }
        }
    }
    let turn = signed_turn(v.me.heading, goal);
    let mut speed = v.spec.top_speed;
    // The light mortar would spend almost its entire recharge moving.
    // Slow it long enough to bank the next shot.
    if v.me.energy < if mortar(v.spec) { 48.0 } else { 23.0 } {
        speed = maths::min(speed, 0.55 * v.spec.recharge / v.spec.energy_per_metre);
    }
    if turn.abs() > 1.2 || me.dist(dest) < 10. {
        speed = 0.;
    }
    MoveCommand {
        turn,
        target_speed: speed,
    }
}

impl Controller for Pilot {
    fn command(&mut self, v: &View, _: &mut dyn Draws) -> MoveCommand {
        self.gunner.observe(v);
        let cmd = steering(v);
        // A beam's heading starts after our own movement step.
        let speed = v.me.speed
            + maths::clamp(
                cmd.target_speed - v.me.speed,
                -v.spec.acceleration,
                v.spec.acceleration,
            );
        let heading = v.me.heading + maths::clamp(cmd.turn, -v.spec.turn_rate, v.spec.turn_rate);
        let affordable = v.me.energy / v.spec.energy_per_metre;
        let speed = maths::clamp(speed, -affordable, affordable);
        self.origin = v.me.pos + Vec2::from_heading(heading) * speed;
        cmd
    }

    fn fire(&mut self, v: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        self.gunner.fire(v, self.origin)
    }

    fn replay_state(&self) -> Vec<u64> {
        let mut words = vec![self.origin.x.to_bits(), self.origin.y.to_bits()];
        self.gunner.record(&mut words);
        words
    }
}
