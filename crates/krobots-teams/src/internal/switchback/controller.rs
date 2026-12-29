//! Local judgement shared by every variant. A pilot can work from the
//! picture alone. The coach can change the approach and nominate a target,
//! but cannot force a shot through a friend.

use super::navigation::Chart;
use super::{cells, centre, inside, live, normal, priority, shot, side, unit, SEARCH, STAGE};
use krobots_api::catalogue::{Chassis, SizeClass};
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::maths;
use krobots_api::movement::{wrap_heading, MoveCommand};
use krobots_api::orders::{mode, Order, Target, UnitOrder};
use krobots_api::program::{Controller, FireRequest, FriendStatus, View};
use krobots_api::random::Draws;
use krobots_api::sensing::{ContactId, Observation, UnitState};
use krobots_api::unit::Emitter;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Pilot {
    chart: Chart,
    // Stunned friends stop reporting their position. Keep the last one
    // for lane checks. Enemy stun times are estimates from observations.
    friends: Vec<Vec2>,
    stuns: BTreeMap<ContactId, u32>,
    charging: bool,
    stopped: u32,
    backout: u32,
    left: bool,
    movement: MoveCommand,
}

fn plan(v: &View) -> Option<UnitOrder> {
    let Order::Unit(o) = *v.order else {
        return None;
    };
    // SEARCH is a patrol's first waypoint, usable beyond the coach period.
    (o.mode != mode::HOLD && v.tick < o.data[0]).then_some(o)
}

fn focus(v: &View) -> Option<ContactId> {
    match plan(v)?.target {
        Some(Target::Enemy(c)) => Some(c),
        _ => None,
    }
}

fn radius(v: &View, size: SizeClass) -> f64 {
    let cat = &v.mechanics.catalogue;
    match size {
        SizeClass::XS => cat.scout.radius,
        SizeClass::S => cat.chassis(Chassis::S).radius,
        SizeClass::M => cat.chassis(Chassis::M).radius,
        SizeClass::L => cat.chassis(Chassis::L).radius,
    }
}

fn patrol(v: &View) -> Vec2 {
    let a = v.arena;
    let i = v.me.roster_index;
    let forward = Vec2::from_heading(a.inward);
    let scale = maths::min(a.width, a.height);
    // Independent paired lanes. Walk a rectangle after the first crossing.
    let phase = (v.tick / 350 + i as u32 / 4) % 4;
    let depth = [0.15, 0.32, -0.15, -0.28][phase as usize];
    let offset = if phase < 2 { side(i) } else { -side(i) };
    let lane = offset * (0.115 + 0.035 * (i / 4) as f64);
    inside(
        a,
        centre(a) + (forward * depth + normal(forward) * lane) * scale,
    )
}

fn investigate(v: &View) -> Vec2 {
    let me = v.me.pos;
    if let Some(at) = shot(v.picture, v.tick, me, 130) {
        return at;
    }
    if let Some(at) = cells(v.picture, v.arena).min_by(|a, b| me.dist(*a).total_cmp(&me.dist(*b))) {
        if me.dist(at) > 105.0 {
            return at;
        }
        // See round corners and sweep the cell rather than sitting at
        // its centre with a forward-only sensor.
        let angle = f64::from(v.tick / 85) * 1.6 + side(v.me.roster_index);
        return at + Vec2::from_heading(angle) * 115.0;
    }
    patrol(v)
}

fn quarry<'a>(v: &'a View) -> Option<&'a Observation> {
    let tag = focus(v);
    let value = |o: &Observation| {
        let d = v.me.pos.dist(o.pos);
        let focus_bonus = if tag == Some(o.contact) { 135.0 } else { 0.0 };
        let stunned = if o.state == UnitState::Stunned {
            65.0
        } else {
            0.0
        };
        priority(o.size) + focus_bonus - stunned - d - 2.0 * f64::from(v.tick - o.tick)
    };
    v.picture
        .contacts
        .iter()
        .filter(|o| live(o) && v.tick - o.tick <= if o.size == SizeClass::XS { 20 } else { 95 })
        .map(|o| (o, value(o)))
        .max_by(|(a, x), (b, y)| x.total_cmp(y).then(b.contact.cmp(&a.contact)))
        .map(|(o, _)| o)
}

impl Pilot {
    fn observe(&mut self, v: &View) {
        self.chart.survey(v.picture, v.arena, v.spec.radius);
        if self.friends.is_empty() {
            self.friends = v.team.iter().map(|f| f.pad).collect();
        }
        for f in v.team {
            if let FriendStatus::Active { pos, .. } = f.status {
                self.friends[f.roster_index] = pos;
            }
        }
        for o in &v.picture.contacts {
            if o.state == UnitState::Stunned {
                self.stuns.entry(o.contact).or_insert(o.tick);
            } else {
                self.stuns.remove(&o.contact);
            }
        }
        self.charging =
            v.me.energy < if self.charging { 0.55 } else { 0.17 } * v.spec.energy_capacity;
    }

    fn course(&self, v: &View) -> (Vec2, f64) {
        let here = v.me.pos;
        let runner = v.spec.size == SizeClass::S;
        let cruise = if runner { 1.40 } else { v.spec.top_speed };
        let o = plan(v);
        let contact = quarry(v);
        let low = self.charging || o.is_some_and(|p| p.mode == mode::RETREAT);
        if low {
            let away = contact.map_or(v.arena.gate.centre(), |t| here + unit(here - t.pos) * 105.0);
            let goal = o
                .filter(|p| p.mode == mode::RETREAT)
                .map_or(away, |p| p.waypoint);
            let danger = contact.is_some_and(|t| here.dist(t.pos) < 100.0);
            return (goal, if danger { cruise } else { 0.45 });
        }
        if let Some(t) = contact {
            let distance = here.dist(t.pos);
            let flank = o.map_or(side(v.me.roster_index), |p| {
                if p.data[3] == 0 {
                    -1.0
                } else {
                    1.0
                }
            });
            let attack = o.is_some_and(|p| p.mode == mode::ATTACK && v.tick < p.data[2]);
            if let Some(p) = o.filter(|p| p.mode == STAGE && distance > 182.0) {
                return (p.waypoint, cruise);
            }
            let burst = runner
                && (distance < 160.0 || (attack && focus(v) == Some(t.contact)))
                && v.me.energy >= 34.0;
            let speed = if burst { v.spec.top_speed } else { cruise };
            if distance > if runner { 145.0 } else { 202.0 }
                || v.tick - t.tick > 12
                || !self.chart.clear(here, t.pos, 0.1)
            {
                let approach = o
                    .filter(|p| p.mode == mode::ATTACK && distance > 205.0)
                    .map_or(t.pos, |p| p.waypoint);
                return (approach, speed);
            }
            // Cross the line of fire. Keep the Lookout's beam target in
            // its forward sensor until close. The runner can circle faster.
            let toward = unit(t.pos - here);
            let radial = if runner {
                maths::clamp((distance - 52.0) * 0.65, -32.0, 70.0)
            } else {
                maths::clamp((distance - 65.0) * 0.7, -25.0, 86.0)
            };
            let across = if runner {
                60.0
            } else {
                maths::clamp(radial * 1.3, 26.0, 55.0)
            };
            return (
                here + toward * radial + normal(toward) * (flank * across),
                speed,
            );
        }
        if let Some(p) = o {
            if here.dist(p.waypoint) > 38.0
                && (p.mode != SEARCH || shot(v.picture, v.tick, here, 100).is_none())
            {
                return (p.waypoint, cruise);
            }
        }
        (investigate(v), cruise)
    }

    // Predict congestion a few ticks ahead. Deflect around the nearest
    // side of a body, and peel away more sharply when already touching.
    fn separate(&self, v: &View, wanted: Vec2) -> Vec2 {
        let mut steer = wanted;
        let mut avoid = |pos: Vec2, r: f64| {
            let d = pos - v.me.pos;
            let near = v.spec.radius + r;
            let dist = d.len();
            if dist > near + 24.0 || dist < 1e-5 {
                return;
            }
            let line = normal(wanted);
            let s = if d.dot(line) > 0.0 { -1.0 } else { 1.0 };
            if d.dot(wanted) > 0.0 {
                steer = steer + line * (s * (near + 24.0 - dist) / 23.0);
            }
            if dist < near + 9.0 {
                steer = steer - unit(d) * ((near + 9.0 - dist) * 0.19);
            }
        };
        for f in v.team {
            let i = f.roster_index;
            if i == v.me.roster_index {
                continue;
            }
            let r = v.roster[i].spec.radius;
            match f.status {
                FriendStatus::Active { pos, velocity, .. } => avoid(pos + velocity * 3.0, r),
                FriendStatus::Waiting { .. } => avoid(f.pad, v.mechanics.params.launch_pad_radius),
                FriendStatus::Stunned { .. } => avoid(self.friends[i], r),
                FriendStatus::Disabled { .. } => {}
            }
        }
        for o in &v.picture.contacts {
            if o.tick == v.tick && o.state != UnitState::Disabled {
                avoid(o.pos, radius(v, o.size));
            }
        }
        unit(steer)
    }

    fn drive(&mut self, v: &View, draws: &mut dyn Draws) -> MoveCommand {
        let me = v.me;
        let spec = v.spec;
        let (goal, speed) = self.course(v);
        let aim = self.chart.steer(v.arena, me.pos, goal, spec.radius);
        let dir = self.separate(v, unit(aim - me.pos));
        let turn = heading_to(Vec2::default(), dir).map_or(0.0, |h| signed_turn(me.heading, h));
        if me.speed.abs() < 0.01 && self.movement.target_speed.abs() > 0.05 {
            self.stopped += 1;
        } else {
            self.stopped = 0;
        }
        if self.stopped >= 4 && self.backout == 0 {
            self.backout = 13;
            self.left = draws.next_u64() & 1 == 0;
        }
        if self.backout > 0 {
            self.backout -= 1;
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: if self.left { 0.11 } else { -0.11 },
            };
        }
        let target_speed = if turn.abs() > 1.25 || dir == Vec2::default() {
            0.0
        } else if turn.abs() > 0.6 {
            speed * 0.6
        } else {
            speed
        };
        MoveCommand {
            target_speed,
            turn: maths::clamp(turn, -spec.turn_rate, spec.turn_rate),
        }
    }

    // Plan the one step before computing the beam heading. A collision may
    // shorten it, so also keep a margin for either body stopping early.
    fn launch(&self, v: &View) -> (Vec2, f64) {
        let m = v.me;
        let s = v.spec;
        let dv = maths::clamp(
            self.movement.target_speed - m.speed,
            -s.acceleration,
            s.acceleration,
        );
        let speed = m.speed + dv;
        let speed = if s.energy_per_metre > 0.0 {
            maths::min(speed.abs(), m.energy / s.energy_per_metre).copysign(speed)
        } else {
            speed
        };
        let spent = maths::min(m.energy, speed.abs() * s.energy_per_metre);
        let h = wrap_heading(m.heading + self.movement.turn);
        (m.pos + Vec2::from_heading(h) * speed, m.energy - spent)
    }

    fn lane(&self, v: &View, from: Vec2, end: Vec2) -> bool {
        self.chart.clear(from, end, 0.01)
            && v.team.iter().all(|f| {
                let i = f.roster_index;
                if i == v.me.roster_index {
                    return true;
                }
                let (p, margin) = match f.status {
                    FriendStatus::Active {
                        pos,
                        protected: false,
                        ..
                    } => (pos, v.mechanics.movement.speed_cap),
                    FriendStatus::Stunned { .. } => {
                        (self.friends[i], v.mechanics.movement.speed_cap)
                    }
                    _ => return true,
                };
                point_segment_dist(p, from, end)
                    > v.roster[i].spec.radius + margin + v.spec.top_speed
            })
    }

    fn aim(&self, v: &View, from: Vec2, range: f64) -> Option<f64> {
        let tag = focus(v);
        let target = |o: &Observation| {
            if !live(o) || v.tick - o.tick > 3 {
                return None;
            }
            let stun = o.state == UnitState::Stunned;
            if stun
                && self.stuns.get(&o.contact).is_some_and(|&t| {
                    v.tick - t + 1
                        < v.mechanics
                            .params
                            .stun_grace(v.mechanics.params.reboot_ticks)
                })
            {
                return None;
            }
            let r = radius(v, o.size);
            let point = o.pos + o.velocity * f64::from(v.tick - o.tick + 1);
            let d = from.dist(point);
            if d > range + r || d < 1e-6 {
                return None;
            }
            let direction = unit(point - from);
            let end = point - direction * r;
            let limit = if o.tick < v.tick || o.size == SizeClass::XS {
                from + direction * range
            } else {
                end
            };
            if !self.lane(v, from, limit) {
                return None;
            }
            // Keep a grace shield from consuming the volley.
            if v.picture.contacts.iter().any(|other| {
                other.contact != o.contact
                    && other.tick == v.tick
                    && live(other)
                    && point_segment_dist(other.pos + other.velocity, from, end)
                        < radius(v, other.size)
            }) {
                return None;
            }
            let chance = v.mechanics.catalogue.beam_accuracy.chance(
                r,
                maths::max(d - r, 0.0),
                range,
                o.velocity.cross(direction).abs(),
            );
            let value = chance * 200.0
                + priority(o.size) * 0.42
                + if stun { 180.0 } else { 0.0 }
                + if tag == Some(o.contact) { 65.0 } else { 0.0 }
                - f64::from(v.tick - o.tick) * 45.0;
            Some((value, o.contact, point))
        };
        let best = v
            .picture
            .contacts
            .iter()
            .filter_map(target)
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        let p = if let Some((_, _, p)) = best {
            p
        } else {
            // A recent launch is a useful blind aim, especially for a
            // proximity-only Runner. Do not fire at a broadcast cell.
            let p = shot(v.picture, v.tick, from, 2)?;
            let d = from.dist(p);
            if d > range || d < 1.0 || !self.lane(v, from, from + unit(p - from) * range) {
                return None;
            }
            p
        };
        heading_to(from, p)
    }
}

impl Controller for Pilot {
    fn command(&mut self, v: &View, draws: &mut dyn Draws) -> MoveCommand {
        self.observe(v);
        self.movement = self.drive(v, draws);
        self.movement
    }

    fn fire(&mut self, v: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        if v.me.protected {
            return vec![];
        }
        let FriendStatus::Active { ready, .. } = &v.team[v.me.roster_index].status else {
            return vec![];
        };
        let (from, mut budget) = self.launch(v);
        let mut requests = Vec::new();
        for (i, emitter) in v.spec.emitters.iter().enumerate() {
            let Emitter::Beam(_, beam) = emitter else {
                continue;
            };
            if ready[i] > v.tick || budget < beam.energy {
                continue;
            }
            if let Some(angle) = self.aim(v, from, beam.range) {
                requests.push(FireRequest::beam(i, angle));
                budget -= beam.energy;
            }
        }
        requests
    }

    fn replay_state(&self) -> Vec<u64> {
        // Chart and its flood are pure functions of published geometry,
        // this unit's immutable radius and the requested destination cell.
        let mut state = vec![
            u64::from(self.charging),
            self.stopped.into(),
            self.backout.into(),
            self.left.into(),
            self.movement.target_speed.to_bits(),
            self.movement.turn.to_bits(),
            self.friends.len() as u64,
        ];
        for f in &self.friends {
            state.extend([f.x.to_bits(), f.y.to_bits()]);
        }
        for (id, t) in &self.stuns {
            state.extend([u64::from(id.0), u64::from(*t)]);
        }
        state
    }
}
