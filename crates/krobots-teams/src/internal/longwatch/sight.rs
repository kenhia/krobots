//! What Longwatch makes of the shared information. The coach and every
//! controller hold the same team picture, so they work these out the same
//! way: that is how units without orders still act together.

use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::helpers::heading_to;
use krobots_api::maths;
use krobots_api::program::{Arena, CoachView, FriendStatus, FriendlyReport, RosterEntry, View};
use krobots_api::sensing::{Observation, Picture, TeamLabel, UnitState};
use krobots_api::unit::{Emitter, UnitKind, UnitSpec};

/// How old a sighting may be and still say where to go, ticks.
const SIGHTING_MEMORY: u32 = 240;
/// How old a firing reveal may be and still say where to go, ticks.
const REVEAL_MEMORY: u32 = 300;

/// The part of a view that the coach's and a controller's have in common.
#[derive(Clone, Copy)]
pub(super) struct Sight<'a> {
    pub(super) tick: u32,
    pub(super) team: &'a [FriendlyReport],
    pub(super) picture: &'a Picture,
    pub(super) arena: &'a Arena,
    pub(super) roster: &'a [RosterEntry],
}

impl<'a> From<&View<'a>> for Sight<'a> {
    fn from(v: &View<'a>) -> Self {
        Self {
            tick: v.tick,
            team: v.team,
            picture: v.picture,
            arena: v.arena,
            roster: v.roster,
        }
    }
}

impl<'a> From<&CoachView<'a>> for Sight<'a> {
    fn from(v: &CoachView<'a>) -> Self {
        Self {
            tick: v.tick,
            team: v.team,
            picture: v.picture,
            arena: v.arena,
            roster: v.roster,
        }
    }
}

/// What a unit is for, read from its design, so that the program can take
/// any roster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    /// The league's scout, steered by scout orders only.
    Scout,
    /// Carries a lob: the battery.
    Gun,
    /// Carries beams and no lob.
    Guard,
    /// Unarmed and not the league's scout.
    Spotter,
}

pub(super) fn role(spec: &UnitSpec) -> Role {
    if spec.kind == UnitKind::Scout {
        Role::Scout
    } else if spec.emitters.iter().any(|e| matches!(e, Emitter::Lob(..))) {
        Role::Gun
    } else if spec.emitters.is_empty() {
        Role::Spotter
    } else {
        Role::Guard
    }
}

/// A guess at an enemy's price and full integrity from its size, which is
/// all an observation shows.
pub(super) fn worth(size: SizeClass) -> (f64, f64) {
    match size {
        SizeClass::XS => (30.0, 1.0),
        SizeClass::S => (65.0, 2.0),
        SizeClass::M => (130.0, 5.0),
        SizeClass::L => (250.0, 9.0),
    }
}

/// `v` as a unit vector, or `fallback` if it has no length.
pub(super) fn unit(v: Vec2, fallback: Vec2) -> Vec2 {
    let len = v.len();
    if len > 1e-9 {
        v * (1.0 / len)
    } else {
        fallback
    }
}

impl Sight<'_> {
    /// Where each active friend of the given role is, with its place.
    pub(super) fn active(&self, wanted: Role) -> Vec<(usize, Vec2)> {
        self.team
            .iter()
            .filter(|r| role(&self.roster[r.roster_index].spec) == wanted)
            .filter_map(|r| match r.status {
                FriendStatus::Active { pos, .. } => Some((r.roster_index, pos)),
                _ => None,
            })
            .collect()
    }

    /// The middle of the battery; of the guards if it has no gun active;
    /// of the team's gate if it has neither.
    pub(super) fn middle(&self) -> Vec2 {
        let mut at = self.active(Role::Gun);
        if at.is_empty() {
            at = self.active(Role::Guard);
        }
        if at.is_empty() {
            return self.arena.gate.centre();
        }
        at.iter().fold(Vec2::default(), |a, (_, p)| a + *p) * (1.0 / at.len() as f64)
    }

    /// Straight in from the team's gate.
    pub(super) fn inward(&self) -> Vec2 {
        Vec2::from_heading(self.arena.inward)
    }

    /// `p`, moved inside the field by at least `margin`.
    pub(super) fn inside(&self, p: Vec2, margin: f64) -> Vec2 {
        Vec2::new(
            maths::clamp(p.x, margin, self.arena.width - margin),
            maths::clamp(p.y, margin, self.arena.height - margin),
        )
    }

    /// Contacts that may still be in play and were seen within `age` ticks.
    pub(super) fn recent(&self, age: u32) -> impl Iterator<Item = &Observation> + '_ {
        let tick = self.tick;
        self.picture
            .contacts
            .iter()
            .filter(move |o| tick - o.tick <= age && !matches!(o.state, UnitState::Disabled))
    }

    /// Where the enemy is, as well as the team can tell, measured from
    /// `from`: a recent sighting of something bigger than a scout; else the
    /// newest shot heard; else the nearest cell of the latest broadcast;
    /// else an enemy gate. `None` before there is any evidence.
    pub(super) fn quarry(&self, from: Vec2) -> Option<Vec2> {
        let seen = self
            .recent(SIGHTING_MEMORY)
            .filter(|o| o.size != SizeClass::XS)
            .map(|o| (from.dist(o.pos) + f64::from(self.tick - o.tick), o))
            .min_by(|(a, o), (b, p)| a.total_cmp(b).then(o.contact.cmp(&p.contact)));
        if let Some((_, o)) = seen {
            return Some(o.pos);
        }
        if let Some(r) = self.picture.reveals.last() {
            if self.tick - r.tick <= REVEAL_MEMORY {
                return Some(r.pos);
            }
        }
        let (w, h) = (self.arena.width, self.arena.height);
        let cell = self.picture.broadcasts.last().and_then(|b| {
            b.teams
                .iter()
                .filter(|(label, _)| *label != TeamLabel(0))
                .flat_map(|(_, cells)| cells.iter())
                .map(|c| c.centre(w, h))
                .min_by(|a, b| from.dist(*a).total_cmp(&from.dist(*b)))
        });
        cell.or_else(|| self.picture.gates.first().map(|g| g.area.centre()))
    }

    /// Where the battery waits before there is any evidence.
    pub(super) fn staging(&self) -> Vec2 {
        self.inside(self.arena.gate.centre() + self.inward() * 230.0, 60.0)
    }

    /// This unit's sideways place in its role's line: 0 in the middle, then
    /// one either side.
    pub(super) fn rank(&self, me: usize) -> f64 {
        let mine = role(&self.roster[me].spec);
        let peers = |e: &&RosterEntry| role(&e.spec) == mine;
        let n = self.roster.iter().filter(peers).count();
        let k = self.roster[..me].iter().filter(peers).count();
        k as f64 - (n as f64 - 1.0) / 2.0
    }

    /// A place in a line `depth` short of `target`, facing it from `from`,
    /// `rank` places of `gap` metres to the side.
    pub(super) fn post(&self, target: Vec2, from: Vec2, depth: f64, rank: f64, gap: f64) -> Vec2 {
        let back = unit(from - target, -self.inward());
        let side = Vec2::new(-back.y, back.x);
        self.inside(target + back * depth + side * (rank * gap), 25.0)
    }
}

/// The heading from `a` to `b`, or `keep` if they are the same point.
pub(super) fn heading(a: Vec2, b: Vec2, keep: f64) -> f64 {
    heading_to(a, b).unwrap_or(keep)
}
