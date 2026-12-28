//! What to shoot at, and the memory it takes to choose well.
//!
//! **The battery shares one fire plan without talking.** Every controller
//! holds the same picture and the same reports, so each works out the plan
//! for all the guns that can fire this tick ([`Memory::battery`]), notes
//! every shot in it, and fires its own. That spreads the lobs over the
//! targets with no message and no order.

use super::sight::{heading, role, worth, Role, Sight};
use krobots_api::catalogue::{LobSpec, SizeClass};
use krobots_api::clearance::block_dist_to_segment;
use krobots_api::geom::{point_segment_dist, Vec2};
use krobots_api::maths;
use krobots_api::program::{Aim, FireRequest, FriendStatus, View};
use krobots_api::sensing::{ContactId, UnitState};
use krobots_api::unit::Emitter;

/// A target that has stayed within this distance has not moved, m.
const STILL: f64 = 8.0;
/// A target that has not moved for this long is taken to be standing, ticks.
const DWELL: u32 = 30;
/// A lob is not worth its energy and its reveal below this, credits.
const WORTHWHILE: f64 = 3.0;
/// How long a shot heard still marks a target, ticks.
const HEARD: u32 = 90;
/// Two shots heard this close together came from one standing unit, m.
const SAME_PLACE: f64 = 12.0;
/// No lob fires twice within this many ticks.
const RAPID: u32 = 75;
/// How often a target's place is noted, ticks. Divides every lob's flight.
const BEAT: u32 = 10;
/// How many places are kept.
const BEATS: usize = 13;
/// The guesses at how a target will move: as a part of its velocity kept up
/// for the whole flight. Straight on, half way, standing.
const GUESSES: [f64; 3] = [1.0, 0.5, 0.0];
/// How many tries the first guess at a chance counts for.
const PRIOR: f64 = 3.0;
/// How far inside a lob's range limits the aim is kept, m: the shot leaves
/// from where the unit is after this tick's movement.
const LOB_MARGIN: f64 = 3.0;

/// What is remembered of one contact.
#[derive(Clone, Debug)]
struct Track {
    contact: ContactId,
    /// Where it was when it last moved, and when.
    anchor: Vec2,
    since: u32,
    /// When it was stunned, and whether that was seen as it happened.
    stunned: Option<(u32, bool)>,
    seen: u32,
    /// When it last fired, as far as is known, and whether it fires too
    /// often, or is too small, for its weapon to be a lob.
    fired: Option<u32>,
    beams: bool,
    /// Where it was and how it was moving, every [`BEAT`] ticks while it
    /// has been in sight, oldest first.
    path: Vec<(u32, Vec2, Vec2)>,
}

impl Track {
    /// Notes where it is, on the beat.
    fn note(&mut self, tick: u32, pos: Vec2, velocity: Vec2) {
        if !tick.is_multiple_of(BEAT) {
            return;
        }
        if self.path.last().is_some_and(|(t, ..)| tick - t > BEAT) {
            self.path.clear();
        }
        if self.path.len() == BEATS {
            self.path.remove(0);
        }
        self.path.push((tick, pos, velocity));
    }

    /// Where it will be `flight` ticks after being seen at `pos`, by the
    /// guess that has served best on this very target, and how often such
    /// a guess has come within `blast` of the truth. `prior` is the chance
    /// for a target nothing is known about.
    fn foresee(
        &self,
        pos: Vec2,
        velocity: Vec2,
        flight: u32,
        blast: f64,
        prior: f64,
    ) -> (Vec2, f64) {
        let mut best = (pos, 0.0);
        for guess in GUESSES {
            let mut hits = 0.0;
            let mut tries = 0.0;
            for (n, (t, p, v)) in self.path.iter().enumerate() {
                if let Some((_, q, _)) = self.path[n..].iter().find(|(u, ..)| *u == t + flight) {
                    tries += 1.0;
                    if (*p + *v * (guess * f64::from(flight))).dist(*q) <= 0.7 * blast {
                        hits += 1.0;
                    }
                }
            }
            // Going straight on is the likeliest guess with nothing to go
            // on; the others start lower.
            let start = if guess == 1.0 { prior } else { 0.7 * prior };
            let sure = (start * PRIOR + hits) / (PRIOR + tries);
            if sure > best.1 {
                best = (pos + velocity * (guess * f64::from(flight)), sure);
            }
        }
        best
    }
}

/// A lob in the air, as the plan has it.
#[derive(Clone, Copy, Debug)]
struct Shot {
    lands: u32,
    at: Vec2,
    contact: Option<ContactId>,
    /// The integrity it is expected to remove.
    expected: f64,
}

/// Somewhere a lob would do some good.
#[derive(Clone, Copy, Debug)]
struct Mark {
    at: Vec2,
    contact: Option<ContactId>,
    /// The chance that the target is there when the lob lands.
    sure: f64,
    /// What a hit pays, credits.
    gain: f64,
    /// How much integrity there is to remove, less what is on its way.
    left: f64,
    full: f64,
}

impl Mark {
    /// Leaves the integrity that `shot` should remove out of what is left.
    fn allow(&mut self, shot: &Shot) {
        let same = match self.contact {
            Some(c) => shot.contact == Some(c),
            None => shot.at.dist(self.at) < 20.0,
        };
        if same {
            self.left = maths::max(self.left - shot.expected, 0.0);
        }
    }
}

/// One controller's memory of the enemy and of the battery's shots.
#[derive(Clone, Debug, Default)]
pub(super) struct Memory {
    tracks: Vec<Track>,
    shots: Vec<Shot>,
    /// Each friend's last reported position: a stunned one reports none,
    /// but still stands there and still counts as hit.
    friends: Vec<Option<Vec2>>,
}

impl Memory {
    pub(super) fn words(&self) -> Vec<u64> {
        let id = |c: Option<ContactId>| c.map_or(0, |c| u64::from(c.0) + 1);
        let mut v = vec![self.tracks.len() as u64, self.shots.len() as u64];
        for t in &self.tracks {
            v.extend([
                u64::from(t.contact.0),
                t.anchor.x.to_bits(),
                t.anchor.y.to_bits(),
                u64::from(t.since),
                t.stunned
                    .map_or(0, |(s, w)| (u64::from(s) + 1) * 2 + u64::from(w)),
                u64::from(t.seen),
                t.fired.map_or(0, |f| u64::from(f) + 1),
                u64::from(t.beams),
                t.path.len() as u64,
            ]);
            for (at, p, u) in &t.path {
                v.push(u64::from(*at));
                v.extend([p.x, p.y, u.x, u.y].map(f64::to_bits));
            }
        }
        for s in &self.shots {
            v.extend([
                u64::from(s.lands),
                s.at.x.to_bits(),
                s.at.y.to_bits(),
                id(s.contact),
                s.expected.to_bits(),
            ]);
        }
        for f in &self.friends {
            match f {
                None => v.push(0),
                Some(p) => v.extend([1, p.x.to_bits(), p.y.to_bits()]),
            }
        }
        v
    }

    /// Takes in this tick's picture. Once a tick, before anything else.
    pub(super) fn update(&mut self, view: &View) {
        let tick = view.tick;
        self.shots.retain(|s| s.lands > tick);
        self.friends.resize(view.team.len(), None);
        for r in view.team {
            match r.status {
                FriendStatus::Active { pos, .. } => self.friends[r.roster_index] = Some(pos),
                FriendStatus::Stunned { .. } => {}
                _ => self.friends[r.roster_index] = None,
            }
        }
        for o in view.picture.contacts.iter().filter(|o| o.tick == tick) {
            let down = matches!(o.state, UnitState::Stunned);
            match self.tracks.iter_mut().find(|t| t.contact == o.contact) {
                Some(t) => {
                    if t.anchor.dist(o.pos) > STILL {
                        t.anchor = o.pos;
                        t.since = tick;
                    }
                    t.stunned = match (down, t.stunned) {
                        (false, _) => None,
                        (true, None) => Some((tick, t.seen + 3 >= tick)),
                        (true, was) => was,
                    };
                    t.seen = tick;
                }
                None => self.tracks.push(Track {
                    contact: o.contact,
                    anchor: o.pos,
                    since: tick,
                    stunned: down.then_some((tick, false)),
                    seen: tick,
                    fired: None,
                    beams: matches!(o.size, SizeClass::XS | SizeClass::S),
                    path: Vec::new(),
                }),
            }
            if let Some(t) = self.tracks.iter_mut().find(|t| t.contact == o.contact) {
                t.note(tick, o.pos, o.velocity);
            }
        }
        // A shot heard now left from where its shooter stands now, before
        // this tick's movement: so it can be told whose it was.
        for r in view.picture.reveals.iter().rev() {
            if r.tick + 1 < tick {
                break;
            }
            let shooter = view
                .picture
                .contacts
                .iter()
                .find(|o| o.tick == tick && o.pos.dist(r.pos) < 0.5);
            if let Some(o) = shooter {
                if let Some(t) = self.tracks.iter_mut().find(|t| t.contact == o.contact) {
                    t.beams |= t.fired.is_some_and(|f| r.tick > f && r.tick - f < RAPID);
                    t.fired = Some(r.tick);
                }
            }
        }
    }

    /// Whether a lob may have been launched last tick from where it could
    /// reach `me`. A shot by a unit known to fire beams is not one, nor is
    /// one of several in quick succession from about the same place.
    pub(super) fn incoming(&self, view: &View, me: Vec2) -> bool {
        let tick = view.tick;
        let heard = || view.picture.reveals.iter().rev();
        heard().take_while(|r| r.tick + 1 >= tick).any(|r| {
            let shooter = view
                .picture
                .contacts
                .iter()
                .find(|o| o.tick == tick && o.pos.dist(r.pos) < 0.5);
            let beams = match shooter {
                Some(o) => self.track(o.contact).is_some_and(|t| t.beams),
                None => heard()
                    .take_while(|p| p.tick + RAPID > r.tick)
                    .any(|p| p.tick < r.tick && p.pos.dist(r.pos) < 40.0),
            };
            !beams && (115.0..=620.0).contains(&r.pos.dist(me))
        })
    }

    fn track(&self, c: ContactId) -> Option<&Track> {
        self.tracks.iter().find(|t| t.contact == c)
    }

    /// Everything worth a lob of this kind launched now.
    fn marks(&self, view: &View, lob: &LobSpec) -> Vec<Mark> {
        let tick = view.tick;
        let lands = tick + lob.flight;
        let params = &view.mechanics.params;
        let sight = Sight::from(view);
        let power = f64::from(lob.power);
        let mut marks = Vec::new();
        for o in sight.recent(params.reboot_ticks) {
            let Some(t) = self.track(o.contact) else {
                continue;
            };
            let age = tick - o.tick;
            let (value, full) = worth(o.size);
            let hit = |start: f64, ip: f64| 0.4 * start * maths::min(power, ip) / ip;
            let (at, sure, gain, left) = if let Some((s, seen)) = t.stunned {
                // Nothing can finish it before its grace ends; after that
                // any hit takes the half of its price that is left.
                if lands < s + params.stun_grace(params.reboot_ticks) {
                    if seen {
                        continue;
                    }
                    (o.pos, 0.5, 0.5 * value, 1.0)
                } else if lands < s + params.reboot_ticks {
                    (o.pos, if seen { 1.0 } else { 0.7 }, 0.5 * value, 1.0)
                } else {
                    // Back up by then, with half its integrity.
                    let ip = maths::max(1.0, (full / 2.0).ceil());
                    (o.pos, 0.4, hit(0.5 * value, ip), ip)
                }
            } else {
                let fresh = 1.0 - f64::from(age) / 60.0;
                if fresh <= 0.0 {
                    continue;
                }
                let kill = if full <= power { 0.1 * value } else { 0.0 };
                let gain = hit(value, full) + kill;
                let still = o.tick - t.since >= DWELL;
                if still || o.velocity.len() < 0.1 {
                    let sure = if still { 0.9 } else { 0.55 };
                    (o.pos, sure * fresh, gain, full)
                } else {
                    let run = o.velocity.len() * f64::from(lob.flight);
                    let prior = maths::max(0.12, 0.55 - run / 250.0);
                    let (at, sure) =
                        t.foresee(o.pos, o.velocity, lob.flight + age, lob.blast_radius, prior);
                    (sight.inside(at, 5.0), sure * fresh, gain, full)
                }
            };
            marks.push(Mark {
                at,
                contact: Some(o.contact),
                sure,
                gain,
                left,
                full: left,
            });
        }
        self.heard(view, &mut marks, power);
        for m in &mut marks {
            for s in &self.shots {
                m.allow(s);
            }
        }
        marks
    }

    /// Shots heard from units nobody sees: firing gives a place away, and a
    /// second shot from the same place says the shooter is standing there.
    fn heard(&self, view: &View, marks: &mut Vec<Mark>, power: f64) {
        let tick = view.tick;
        let reveals = view.picture.reveals.iter().map(|r| (r.tick, r.pos));
        let reports = view.picture.hit_reports.iter();
        let heard: Vec<(u32, Vec2)> = reveals
            .chain(reports.map(|r| (r.launch_tick, r.launch_pos)))
            .filter(|(t, _)| tick - t <= 3 * HEARD)
            .collect();
        let (value, full) = worth(SizeClass::M);
        let mut places: Vec<Vec2> = Vec::new();
        for &(t, at) in heard.iter().filter(|(t, _)| tick - t <= HEARD) {
            let known =
                view.picture.contacts.iter().any(|o| {
                    tick - o.tick <= 60 && o.pos.dist(at) < 40.0 && o.size != SizeClass::XS
                });
            if known || places.iter().any(|p| p.dist(at) < SAME_PLACE) {
                continue;
            }
            places.push(at);
            let again = heard
                .iter()
                .any(|(u, p)| u.abs_diff(t) >= 15 && p.dist(at) < SAME_PLACE);
            // Heard, but not seen by a scout that ought to see it: gone.
            let gone = Sight::from(view)
                .active(Role::Scout)
                .iter()
                .any(|(_, p)| p.dist(at) < 150.0);
            let sure = if again { 0.6 } else { 0.35 } * (1.0 - f64::from(tick - t) / 120.0);
            marks.push(Mark {
                at,
                contact: None,
                sure: if gone { 0.3 * sure } else { sure },
                gain: 0.4 * value * power / full,
                left: full,
                full,
            });
        }
    }

    /// What a lob of this kind at `aim` is expected to earn, less what it
    /// would cost in friends hit.
    fn value(&self, view: &View, lob: &LobSpec, marks: &[Mark], aim: Vec2, scatter: f64) -> f64 {
        let mut sum = 0.0;
        for m in marks {
            let d = m.at.dist(aim);
            let near = if d < 1.0 {
                1.0
            } else if d < lob.blast_radius {
                0.7
            } else {
                0.0
            };
            sum += near * m.sure * m.gain * maths::min(1.0, m.left / maths::max(m.full, 1e-9));
        }
        for r in view.team {
            let Some(at) = self.friends[r.roster_index] else {
                continue;
            };
            let moved = match r.status {
                FriendStatus::Active { velocity, .. } => velocity * f64::from(lob.flight),
                _ => Vec2::default(),
            };
            let d = maths::min(at.dist(aim), (at + moved).dist(aim));
            let chance = if d < lob.blast_radius {
                1.0
            } else if d < lob.blast_radius + scatter {
                0.4
            } else {
                continue;
            };
            let spec = &view.roster[r.roster_index].spec;
            let part = maths::min(1.0, f64::from(lob.power) / f64::from(spec.ip));
            sum -= chance * 0.6 * f64::from(spec.price) * part;
        }
        sum
    }

    /// The battery's plan for this tick, and this unit's part in it: at
    /// each step the gun and the mark that are worth most together, until
    /// no pair is worthwhile.
    pub(super) fn battery(&mut self, view: &View) -> Vec<FireRequest> {
        let mut free: Vec<(usize, usize, Vec2, LobSpec)> = Vec::new();
        for r in view.team {
            let FriendStatus::Active {
                pos,
                energy,
                protected: false,
                ref ready,
                ..
            } = r.status
            else {
                continue;
            };
            let mut store = energy;
            let emitters = &view.roster[r.roster_index].spec.emitters;
            for (n, e) in emitters.iter().enumerate() {
                if let Emitter::Lob(_, l) = e {
                    if ready[n] <= view.tick && store >= l.energy + 1.0 {
                        store -= l.energy;
                        free.push((r.roster_index, n, pos, *l));
                    }
                }
            }
        }
        let mut mine = Vec::new();
        if free.is_empty() {
            return mine;
        }
        let mut marks: Vec<Vec<Mark>> =
            free.iter().map(|(.., lob)| self.marks(view, lob)).collect();
        while !free.is_empty() {
            let mut best: Option<(f64, usize, Mark)> = None;
            for (k, (_, _, from, lob)) in free.iter().enumerate() {
                for m in &marks[k] {
                    let d = from.dist(m.at);
                    if d < lob.min_range + LOB_MARGIN || d > lob.max_range - LOB_MARGIN {
                        continue;
                    }
                    let scatter = view.mechanics.catalogue.lob_scatter_fraction * d;
                    let v = self.value(view, lob, &marks[k], m.at, scatter);
                    if v >= WORTHWHILE && best.is_none_or(|(b, _, _)| v > b) {
                        best = Some((v, k, *m));
                    }
                }
            }
            let Some((_, k, m)) = best else {
                break;
            };
            let (who, emitter, _, lob) = free.remove(k);
            marks.remove(k);
            let shot = Shot {
                lands: view.tick + lob.flight,
                at: m.at,
                contact: m.contact,
                expected: m.sure * f64::from(lob.power),
            };
            marks.iter_mut().flatten().for_each(|m| m.allow(&shot));
            self.shots.push(shot);
            if who == view.me.roster_index {
                mine.push(FireRequest {
                    emitter,
                    aim: Aim::Point(m.at),
                    target: m.contact,
                });
            }
        }
        mine
    }

    /// This unit's beams, each at the target worth most to it.
    pub(super) fn beams(&self, view: &View) -> Vec<FireRequest> {
        let me = view.me.pos;
        let params = &view.mechanics.params;
        let accuracy = &view.mechanics.catalogue.beam_accuracy;
        let mut spent: Vec<(ContactId, f64)> = Vec::new();
        let mut out = Vec::new();
        for (n, e) in view.spec.emitters.iter().enumerate() {
            let Emitter::Beam(_, b) = e else {
                continue;
            };
            let mut best: Option<(f64, ContactId, Vec2, f64)> = None;
            for o in view.picture.contacts.iter().filter(|o| {
                let open = matches!(
                    o.state,
                    UnitState::Active { protected: false } | UnitState::Stunned
                );
                o.tick == view.tick && open
            }) {
                let d = me.dist(o.pos);
                if d > b.range || d < 1e-6 || !self.clear(view, o.pos) {
                    continue;
                }
                let (value, full) = worth(o.size);
                let power = f64::from(b.power);
                let gain = match self.track(o.contact).and_then(|t| t.stunned) {
                    Some((s, _)) if view.tick < s + params.stun_grace(params.fast_reboot_ticks) => {
                        continue
                    }
                    Some(_) => 0.5 * value,
                    None => 0.4 * value * maths::min(power, full) / full,
                };
                let across = ((o.pos - me).cross(o.velocity) / d).abs();
                let size = radius_of(view, o.size);
                let chance = accuracy.chance(size, d, b.range, across);
                let used: f64 = spent
                    .iter()
                    .filter(|(c, _)| *c == o.contact)
                    .map(|(_, p)| p)
                    .sum();
                let v = chance * gain * maths::max(0.05, 1.0 - used / full);
                if best.is_none_or(|(w, ..)| v > w) {
                    best = Some((v, o.contact, o.pos, chance * power));
                }
            }
            if let Some((_, c, at, expected)) = best {
                spent.push((c, expected));
                out.push(FireRequest::beam(n, heading(me, at, view.me.heading)));
            }
        }
        out
    }

    /// Whether a beam to `to` meets no friend and no known obstacle first.
    fn clear(&self, view: &View, to: Vec2) -> bool {
        let me = view.me.pos;
        let friends = self.friends.iter().enumerate().all(|(k, p)| match p {
            Some(p) if k != view.me.roster_index => {
                point_segment_dist(*p, me, to) > view.roster[k].spec.radius + 4.0
            }
            _ => true,
        });
        friends
            && view
                .picture
                .obstacles
                .iter()
                .flat_map(|o| o.blocks.iter())
                .all(|(c, s)| block_dist_to_segment(*c, s, me, to) > 0.0)
    }
}

/// The footprint radius of an observed size.
fn radius_of(view: &View, size: SizeClass) -> f64 {
    let cat = &view.mechanics.catalogue;
    cat.chassis
        .iter()
        .find(|c| SizeClass::from(c.chassis) == size)
        .map_or(cat.scout.radius, |c| c.radius)
}

/// Whether this unit carries a lob.
pub(super) fn is_gun(view: &View) -> bool {
    role(view.spec) == Role::Gun
}
