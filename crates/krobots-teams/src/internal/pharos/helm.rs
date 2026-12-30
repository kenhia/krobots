use super::{quarry, search, side, unit};
use krobots_api::catalogue::SizeClass;
use krobots_api::clearance::block_dist_to_segment;
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::maths;
use krobots_api::movement::MoveCommand;
use krobots_api::orders::{mode, Order, UnitOrder};
use krobots_api::program::{FriendStatus, View};
use krobots_api::sensing::{cell_square, Picture};

pub(super) fn signal(v: &View) -> Option<UnitOrder> {
    match *v.order {
        Order::Unit(o)
            if o.mode != mode::HOLD
                && v.tick.abs_diff(o.data[0]) < v.mechanics.params.coach_period
                && o.data[0] <= v.tick =>
        {
            Some(o)
        }
        _ => None,
    }
}

// A cell fits inside a 29 m circle. Only reconstruct a block when it
// could intersect the proposed path or the beam.
pub(super) fn blocked(p: &Picture, a: Vec2, b: Vec2, r: f64) -> bool {
    p.obstacles
        .iter()
        .flat_map(|o| &o.blocks)
        .any(|(cell, shape)| {
            point_segment_dist(cell_square(*cell).centre(), a, b) <= 29. + r
                && block_dist_to_segment(*cell, shape, a, b) <= r
        })
        || p.pads
            .iter()
            .any(|pad| pad.seen_open.is_none() && pad.disc.dist_to_segment(a, b) <= r)
}

fn course(v: &View) -> Vec2 {
    let me = v.me.pos;
    let mark = quarry(v.picture, v.tick, me);
    let dest = signal(v)
        .map(|o| o.waypoint)
        .unwrap_or_else(|| mark.map_or_else(|| search(v.picture, v.arena, v.tick, me), |o| o.pos));
    let mut d = unit(dest - me);
    if let Some(o) = mark.filter(|o| v.tick - o.tick < 10) {
        let to = unit(o.pos - me);
        let range = me.dist(o.pos);
        let sign = if v.me.roster_index.is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        if o.size == SizeClass::XS || !o.state.senses() {
            d = side(to) * sign + d * 0.35;
        } else if blocked(v.picture, me, o.pos, 0.) {
            // Move past a corner instead of waiting for a covered mark.
            d = to + side(to) * (sign * 0.7);
        } else if range < 300. {
            let stand = if v.spec.emitters.len() > 1 {
                266.
            } else {
                215.
            };
            // Keep opening distance. At the boundary turn in the direction
            // that leaves more open field, rather than reversing every volley.
            let radial = maths::clamp((range - stand) / 45., -1., 1.);
            let centre = Vec2::new(v.arena.width * 0.5, v.arena.height * 0.5);
            let cross = side(to);
            let space = cross.dot(centre - me);
            let sweep = if space.abs() < 60. {
                sign
            } else if space > 0. {
                1.
            } else {
                -1.
            };
            d = d * 0.25 + to * radial + cross * (0.45 * sweep);
        }
    }
    for f in v.team {
        if f.roster_index != v.me.roster_index {
            if let FriendStatus::Active { pos, .. } = f.status {
                let gap = me.dist(pos);
                if gap < 45. {
                    d = d + unit(me - pos) * ((45. - gap) * 0.07);
                }
            }
        }
    }
    d
}

pub(super) fn command(v: &View) -> MoveCommand {
    let p = v.me.pos;
    let dir = heading_to(p, p + course(v)).unwrap_or(v.me.heading);
    let r = v.spec.radius;
    let usable = |h| {
        let q = p + Vec2::from_heading(h) * 36.;
        q.x >= r
            && q.y >= r
            && q.x <= v.arena.width - r
            && q.y <= v.arena.height - r
            && !blocked(v.picture, p, q, r - 0.001)
    };
    let mut aim = dir;
    // Retain a passing side long enough to get around a wall.
    let bias = if ((v.tick / 150) + v.me.roster_index as u32).is_multiple_of(2) {
        1.
    } else {
        -1.
    };
    for offset in [
        0., 0.48, -0.48, 0.95, -0.95, 1.45, -1.45, 1.98, -1.98, 2.7, -2.7,
    ] {
        aim = dir + bias * offset;
        if usable(aim) {
            break;
        }
    }
    let turn = signed_turn(v.me.heading, aim);
    let mut speed = v.spec.top_speed;
    if v.me.energy < 90. {
        let shots: f64 = v
            .spec
            .emitters
            .iter()
            .map(|e| match e {
                krobots_api::unit::Emitter::Beam(_, b) => b.energy / b.cooldown as f64,
                _ => 0.,
            })
            .sum();
        speed = maths::min(
            speed,
            maths::max(0., v.spec.recharge - shots - 0.12) / v.spec.energy_per_metre,
        );
    }
    if turn.abs() > 1.35 {
        speed = 0.;
    }
    MoveCommand {
        target_speed: speed,
        turn,
    }
}

pub(super) fn predict(v: &View, cmd: MoveCommand) -> Vec2 {
    let s = v.spec;
    let h = v.me.heading + maths::clamp(cmd.turn, -s.turn_rate, s.turn_rate);
    let speed = v.me.speed
        + maths::clamp(
            cmd.target_speed - v.me.speed,
            -s.acceleration,
            s.acceleration,
        );
    let limit = v.me.energy / s.energy_per_metre;
    v.me.pos + Vec2::from_heading(h) * maths::clamp(speed, -limit, limit)
}
