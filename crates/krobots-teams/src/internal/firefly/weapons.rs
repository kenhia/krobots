use super::inside;
use krobots_api::catalogue::{LobSpec, SizeClass};
use krobots_api::clearance::BlockRegion;
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::helpers::heading_to;
use krobots_api::orders::{Order, Target};
use krobots_api::program::{FireRequest, FriendStatus, View};
use krobots_api::sensing::{cell_square, ContactId, Observation, UnitState};
use krobots_api::unit::Emitter;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Gunner {
    // An observation bounds the start of a stun from above. Never assume
    // access to an enemy timer or a stunned friendly's current position.
    stunned: BTreeMap<ContactId, (u32, u32)>,
    last: BTreeMap<usize, Vec2>,
}

impl Gunner {
    fn track(&mut self, c: &Observation) {
        if c.state == UnitState::Stunned {
            // A gap can conceal a reboot and a second stun. Repeated
            // reads of the same stale observation do not close the gap.
            let (first, last) = self.stunned.entry(c.contact).or_insert((c.tick, c.tick));
            if c.tick > *last + 1 {
                *first = c.tick;
            }
            *last = c.tick;
        } else {
            self.stunned.remove(&c.contact);
        }
    }

    pub(super) fn observe(&mut self, v: &View) {
        for c in &v.picture.contacts {
            self.track(c);
        }
        for f in v.team {
            if let FriendStatus::Active { pos, .. } = f.status {
                self.last.insert(f.roster_index, pos);
            }
        }
    }

    pub(super) fn record(&self, words: &mut Vec<u64>) {
        words.push(self.stunned.len() as u64);
        for (&id, &(first, last)) in &self.stunned {
            words.extend([u64::from(id.0), u64::from(first), u64::from(last)]);
        }
        words.push(self.last.len() as u64);
        for (&i, p) in &self.last {
            words.extend([i as u64, p.x.to_bits(), p.y.to_bits()]);
        }
    }

    fn vulnerable(&self, c: &Observation, impact: u32, grace: u32) -> bool {
        match c.state {
            UnitState::Active { protected } => !protected,
            UnitState::Stunned => self
                .stunned
                .get(&c.contact)
                .is_some_and(|&(first, _)| impact >= first + grace),
            UnitState::Disabled => false,
        }
    }

    fn friendly(&self, v: &View, i: usize, lead: u32) -> Option<Vec2> {
        match v.team[i].status {
            FriendStatus::Active { pos, velocity, .. } => Some(pos + velocity * f64::from(lead)),
            FriendStatus::Stunned { .. } => self.last.get(&i).copied(),
            _ => None,
        }
    }

    fn clear(&self, v: &View, from: Vec2, to: Vec2) -> bool {
        for (i, entry) in v.roster.iter().enumerate() {
            if i == v.me.roster_index {
                continue;
            }
            if let Some(p) = self.friendly(v, i, 1) {
                if point_segment_dist(p, from, to) < entry.spec.radius + 2.0 {
                    return false;
                }
            }
        }
        v.picture
            .obstacles
            .iter()
            .flat_map(|o| &o.blocks)
            .all(|(cell, shape)| {
                point_segment_dist(cell_square(*cell).centre(), from, to) > 30.
                    || BlockRegion::of(*cell, shape).dist_to_segment(from, to) > 0.01
            })
    }

    fn beam(
        &self,
        v: &View,
        from: Vec2,
        emitter: usize,
        range: f64,
        grace: u32,
    ) -> Option<FireRequest> {
        let focus = match v.order {
            Order::Unit(o) => o.target,
            _ => None,
        };
        v.picture
            .contacts
            .iter()
            .filter(|c| v.tick - c.tick <= 2 && self.vulnerable(c, v.tick, grace))
            .filter_map(|c| {
                let aim = c.pos + c.velocity * f64::from(v.tick - c.tick + 1);
                let distance = from.dist(aim);
                if distance > range || !self.clear(v, from, aim) {
                    return None;
                }
                let heading = heading_to(from, aim)?;
                let priority = if c.state == UnitState::Stunned {
                    0
                } else if c.size == SizeClass::XS {
                    3
                } else if focus == Some(Target::Enemy(c.contact)) {
                    1
                } else {
                    2
                };
                Some(((priority, (distance * 100.) as u32, c.contact), heading))
            })
            .min_by_key(|x| x.0)
            .map(|(_, heading)| FireRequest::beam(emitter, heading))
    }

    fn lob(
        &self,
        v: &View,
        from: Vec2,
        emitter: usize,
        lob: LobSpec,
        grace: u32,
    ) -> Option<FireRequest> {
        let impact = v.tick + lob.flight;
        let radius = lob.blast_radius + lob.max_range * v.mechanics.catalogue.lob_scatter_fraction;
        v.picture
            .contacts
            .iter()
            .filter(|c| c.size != SizeClass::XS && self.vulnerable(c, impact, grace))
            .filter_map(|c| {
                let down = c.state == UnitState::Stunned;
                if v.tick - c.tick > if down { 75 } else { 3 } {
                    return None;
                }
                let aim = inside(v.arena, c.pos + c.velocity * f64::from(impact - c.tick));
                let d = from.dist(aim);
                if d < lob.min_range + 2. || d > lob.max_range - 2. {
                    return None;
                }
                // Reject any shot whose scatter and blast reach a
                // friend's present or projected path.
                for (i, entry) in v.roster.iter().enumerate() {
                    if let (Some(a), Some(b)) =
                        (self.friendly(v, i, 0), self.friendly(v, i, lob.flight))
                    {
                        if point_segment_dist(aim, a, b) <= radius + entry.spec.radius {
                            return None;
                        }
                    }
                }
                Some(((!down, (c.velocity.len() * 100.) as u32, c.contact), aim))
            })
            .min_by_key(|x| x.0)
            .map(|((_, _, contact), aim)| {
                let mut shot = FireRequest::lob(emitter, aim);
                shot.target = Some(contact);
                shot
            })
    }

    pub(super) fn fire(&self, v: &View, from: Vec2) -> Vec<FireRequest> {
        let FriendStatus::Active { ready, .. } = &v.team[v.me.roster_index].status else {
            return vec![];
        };
        if v.me.protected {
            return vec![];
        }
        let params = &v.mechanics.params;
        let grace = (params.reboot_ticks * params.stun_grace_percent).div_ceil(100);
        let mut energy = v.me.energy - from.dist(v.me.pos) * v.spec.energy_per_metre;
        let mut shots = vec![];
        for (i, &e) in v.spec.emitters.iter().enumerate() {
            if ready[i] > v.tick {
                continue;
            }
            let (cost, shot) = match e {
                Emitter::Beam(_, b) if energy >= b.energy => {
                    (b.energy, self.beam(v, from, i, b.range, grace))
                }
                Emitter::Lob(_, l) if energy >= l.energy => {
                    (l.energy, self.lob(v, from, i, l, grace))
                }
                _ => continue,
            };
            if let Some(shot) = shot {
                energy -= cost;
                shots.push(shot);
            }
        }
        shots
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_api::sensing::TeamLabel;

    #[test]
    fn time_the_landing_and_restart_grace_after_a_gap() {
        let mut gun = Gunner::default();
        let mut enemy = Observation {
            contact: ContactId(9),
            pos: Vec2::default(),
            velocity: Vec2::default(),
            size: SizeClass::M,
            team: TeamLabel(1),
            state: UnitState::Stunned,
            tick: 100,
        };
        for t in 100..=120 {
            enemy.tick = t;
            gun.track(&enemy);
        }
        assert!(!gun.vulnerable(&enemy, 119 + 40, 60));
        assert!(gun.vulnerable(&enemy, 120 + 40, 60));
        gun.track(&enemy);
        let mut before = vec![];
        gun.record(&mut before);
        enemy.tick = 300;
        gun.track(&enemy);
        let mut after = vec![];
        gun.record(&mut after);
        assert_ne!(before, after);
        assert!(!gun.vulnerable(&enemy, 300 + 40, 60));
        enemy.state = UnitState::Active { protected: true };
        gun.track(&enemy);
        assert!(gun.stunned.is_empty());
        assert!(!gun.vulnerable(&enemy, 400, 60));
    }
}
