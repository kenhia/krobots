use super::{helm, unit};
use krobots_api::catalogue::SizeClass;
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::helpers::heading_to;
use krobots_api::movement::MoveCommand;
use krobots_api::orders::Target;
use krobots_api::program::{Controller, FireRequest, FriendStatus, View};
use krobots_api::random::Draws;
use krobots_api::sensing::{ContactId, UnitState};
use krobots_api::unit::Emitter;
use std::collections::BTreeMap;

fn radius_of(size: SizeClass) -> f64 {
    match size {
        SizeClass::XS => 3.,
        SizeClass::S => 5.,
        SizeClass::M => 8.,
        SizeClass::L => 12.,
    }
}
#[derive(Default)]
pub(super) struct Gunner {
    origin: Vec2,
    positions: Vec<Option<Vec2>>,
    // First and last ticks observed continuously stunned.
    stuns: BTreeMap<ContactId, (u32, u32)>,
}

impl Gunner {
    fn sight(&mut self, v: &View) {
        self.positions.resize(v.team.len(), None);
        for f in v.team {
            if let FriendStatus::Active { pos, .. } = f.status {
                self.positions[f.roster_index] = Some(pos);
            }
        }
        for o in &v.picture.contacts {
            if o.state == UnitState::Stunned && o.tick == v.tick {
                let interval = self.stuns.entry(o.contact).or_insert((v.tick, v.tick));
                if interval.1 + 1 != v.tick {
                    interval.0 = v.tick;
                }
                interval.1 = v.tick;
            } else {
                self.stuns.remove(&o.contact);
            }
        }
    }

    fn safe(&self, v: &View, q: Vec2) -> bool {
        v.team.iter().all(|f| {
            let i = f.roster_index;
            if i == v.me.roster_index {
                return true;
            }
            let r = v.roster[i].spec.radius;
            let (centre, margin) = match f.status {
                FriendStatus::Active { pos, velocity, .. } => {
                    let spec = &v.roster[i].spec;
                    let error = spec.acceleration + spec.top_speed * spec.turn_rate;
                    (pos + velocity, r + 1. + error)
                }
                FriendStatus::Stunned { .. } => {
                    let Some(last) = self.positions[i] else {
                        return true;
                    };
                    (last, r + v.roster[i].spec.top_speed)
                }
                _ => return true,
            };
            point_segment_dist(centre, self.origin, q) > margin
        })
    }

    fn aim(&self, v: &View, range: f64) -> Option<(f64, bool)> {
        let focus = helm::signal(v).and_then(|o| o.target);
        let params = &v.mechanics.params;
        let grace = params.stun_grace(params.reboot_ticks);
        let mut best = None;
        let mut value = 0.;
        for o in &v.picture.contacts {
            if o.tick != v.tick || !o.state.blocks_vision() {
                continue;
            }
            let finish = o.state == UnitState::Stunned;
            if finish
                && !self
                    .stuns
                    .get(&o.contact)
                    .is_some_and(|&(first, _)| v.tick - first >= grace)
            {
                continue;
            }
            let radius = radius_of(o.size);
            let pos = o.pos + o.velocity;
            let dist = self.origin.dist(pos) - radius;
            if dist > range {
                continue;
            }
            let ray = unit(pos - self.origin);
            let edge = pos - ray * radius;
            if !self.safe(v, pos) || helm::blocked(v.picture, self.origin, edge, 0.) {
                continue;
            }
            // A nearer contact could soak up the beam during stun grace.
            if v.picture.contacts.iter().any(|front| {
                front.contact != o.contact
                    && front.tick == v.tick
                    && front.state == UnitState::Stunned
                    && point_segment_dist(front.pos, self.origin, edge) <= radius_of(front.size)
            }) {
                continue;
            }
            let motion = o.velocity.cross(ray).abs();
            let mut merit = radius * (1. - 0.6 * dist / range) / (1. + motion * 0.5);
            if finish {
                merit *= 2.5;
            }
            if focus == Some(Target::Enemy(o.contact)) {
                merit *= 1.45;
            }
            if o.size == SizeClass::XS {
                merit *= 0.18;
            }
            if merit > value {
                value = merit;
                let single = finish || matches!(o.size, SizeClass::XS | SizeClass::S);
                best = heading_to(self.origin, pos).map(|h| (h, single));
            }
        }
        best
    }
}

impl Controller for Gunner {
    fn command(&mut self, v: &View, _: &mut dyn Draws) -> MoveCommand {
        self.sight(v);
        let cmd = helm::command(v);
        self.origin = helm::predict(v, cmd);
        cmd
    }

    fn fire(&mut self, v: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        let FriendStatus::Active { ref ready, .. } = v.team[v.me.roster_index].status else {
            return vec![];
        };
        if v.me.protected {
            return vec![];
        }
        let mut energy = v.me.energy - self.origin.dist(v.me.pos) * v.spec.energy_per_metre;
        let mut shots = Vec::new();
        for (i, e) in v.spec.emitters.iter().enumerate() {
            let Emitter::Beam(_, b) = e else {
                continue;
            };
            if ready[i] <= v.tick && energy >= b.energy {
                if let Some((angle, single)) = self.aim(v, b.range) {
                    shots.push(FireRequest::beam(i, angle));
                    energy -= b.energy;
                    // If one hit could stun or finish, look again next tick
                    // before committing the other emitter to a cooldown.
                    if single {
                        break;
                    }
                }
            }
        }
        shots
    }

    fn replay_state(&self) -> Vec<u64> {
        let mut words = vec![
            self.origin.x.to_bits(),
            self.origin.y.to_bits(),
            self.positions.len() as u64,
        ];
        for pos in &self.positions {
            if let Some(p) = pos {
                words.extend([1, p.x.to_bits(), p.y.to_bits()]);
            } else {
                words.push(0);
            }
        }
        for (id, (a, b)) in &self.stuns {
            words.extend([id.0 as u64, *a as u64, *b as u64]);
        }
        words
    }
}
