//! What the pieces promise, on small made-up situations.

use super::fire::Memory;
use super::*;
use krobots_api::catalogue::{Catalogue, ComponentId, ComponentKind, SizeClass};
use krobots_api::config::{MatchParams, MovementParams};
use krobots_api::geom::{Rect, Vec2};
use krobots_api::orders::{mode, Order, ScoutOrder, UnitOrder};
use krobots_api::program::{
    Aim, Arena, CoachView, FireRequest, FriendStatus, FriendlyReport, Mechanics, OwnUnit,
    RosterEntry, View,
};
use krobots_api::random::Draws;
use krobots_api::sensing::{ContactId, FiringReveal, Observation, Picture, TeamLabel, UnitState};
use krobots_api::unit::{Emitter, UnitKind, UnitSpec};

struct NoDraws;
impl Draws for NoDraws {
    fn next_u64(&mut self) -> u64 {
        panic!("this call should draw nothing")
    }
    fn unit_f64(&mut self) -> f64 {
        panic!("this call should draw nothing")
    }
}

/// A made-up team and what it sees.
struct Scene {
    tick: u32,
    roster: Vec<RosterEntry>,
    team: Vec<FriendlyReport>,
    picture: Picture,
    arena: Arena,
    mechanics: Mechanics,
}

const LOB_FLIGHT: u32 = 40;

impl Scene {
    fn new(units: &[(UnitKind, Option<ComponentId>, Vec2)]) -> Self {
        let mechanics = Mechanics {
            catalogue: Catalogue::ref9(),
            params: MatchParams::ref9(),
            movement: MovementParams::ref9(),
        };
        let mut roster = Vec::new();
        let mut team = Vec::new();
        for (k, (kind, weapon, pos)) in units.iter().enumerate() {
            let emitters: Vec<Emitter> = weapon
                .iter()
                .map(|id| match mechanics.catalogue.component(*id).kind {
                    ComponentKind::Beam(b) => Emitter::Beam(*id, b),
                    ComponentKind::Lob(l) => Emitter::Lob(*id, l),
                    _ => panic!("not a weapon"),
                })
                .collect();
            let ready = vec![0; emitters.len()];
            roster.push(RosterEntry {
                roster_index: k,
                spec: spec(*kind, emitters),
                pad: *pos,
                deploys_on: 0,
            });
            team.push(FriendlyReport {
                roster_index: k,
                pad: *pos,
                status: FriendStatus::Active {
                    pos: *pos,
                    heading: 0.0,
                    velocity: Vec2::default(),
                    ip: 6,
                    energy: 200.0,
                    protected: false,
                    ready,
                },
            });
        }
        Self {
            tick: 1000,
            roster,
            team,
            picture: Picture {
                contacts: Vec::new(),
                obstacles: Vec::new(),
                gates: Vec::new(),
                pads: Vec::new(),
                teams_seen: 1,
                reveals: Vec::new(),
                hit_reports: Vec::new(),
                broadcasts: Vec::new(),
            },
            arena: Arena {
                width: 1400.0,
                height: 900.0,
                gate: Rect::from_corners(Vec2::new(30.0, 390.0), Vec2::new(210.0, 510.0)),
                inward: 0.0,
                teams: 2,
            },
            mechanics,
        }
    }

    fn see(&mut self, contact: u32, pos: Vec2, size: SizeClass, state: UnitState) {
        self.picture.contacts.retain(|o| o.contact.0 != contact);
        self.picture.contacts.push(Observation {
            contact: ContactId(contact),
            pos,
            velocity: Vec2::default(),
            size,
            team: TeamLabel(1),
            state,
            tick: self.tick,
        });
    }

    fn with_view<T>(&self, k: usize, f: impl FnOnce(&View) -> T) -> T {
        let FriendStatus::Active { pos, energy, .. } = self.team[k].status else {
            panic!("unit {k} is not active")
        };
        let order = Order::Unit(UnitOrder::new(mode::HOLD, self.roster[k].pad));
        f(&View {
            tick: self.tick,
            me: OwnUnit {
                roster_index: k,
                pos,
                heading: 0.0,
                speed: 0.0,
                velocity: Vec2::default(),
                energy,
                protected: false,
                ip: 6,
                pad: self.roster[k].pad,
            },
            spec: &self.roster[k].spec,
            team: &self.team,
            picture: &self.picture,
            arena: &self.arena,
            roster: &self.roster,
            mechanics: &self.mechanics,
            results: &[],
            order: &order,
            refused: None,
        })
    }

    fn battery(&self, k: usize, memory: &mut Memory) -> Vec<FireRequest> {
        self.with_view(k, |v| {
            memory.update(v);
            memory.battery(v)
        })
    }
}

fn spec(kind: UnitKind, emitters: Vec<Emitter>) -> UnitSpec {
    UnitSpec {
        name: "test".into(),
        kind,
        size: SizeClass::M,
        price: 132,
        parts_price: 132,
        radius: 8.0,
        mass: 161.0,
        thrust: 60.0,
        slots_used: 7,
        slots_total: 7,
        ip: 6,
        energy_capacity: 250.0,
        recharge: 1.2,
        sensors: Vec::new(),
        emitters,
        reboots: 1,
        reboot_ticks: 150,
        stun_grace_ticks: 60,
        top_speed: 0.75,
        acceleration: 0.05,
        reverse_speed: 0.375,
        turn_rate: 0.093,
        energy_per_metre: 0.644,
    }
}

const GUN: (UnitKind, Option<ComponentId>) = (UnitKind::Custom, Some(ComponentId::L1));
const GUARD: (UnitKind, Option<ComponentId>) = (UnitKind::Custom, Some(ComponentId::B2));
const ACTIVE: UnitState = UnitState::Active { protected: false };

fn at(
    what: (UnitKind, Option<ComponentId>),
    x: f64,
    y: f64,
) -> (UnitKind, Option<ComponentId>, Vec2) {
    (what.0, what.1, Vec2::new(x, y))
}

/// A unit that is down takes one finishing hit: of two guns that could each
/// give it, one does, and both agree which without a word between them.
#[test]
fn two_guns_do_not_both_finish_one_stunned_unit() {
    let mut s = Scene::new(&[at(GUN, 300.0, 400.0), at(GUN, 300.0, 500.0)]);
    let foe = Vec2::new(600.0, 450.0);
    let mut memory = [Memory::default(), Memory::default()];
    s.tick = 990;
    s.see(1, foe, SizeClass::M, ACTIVE);
    for (k, m) in memory.iter_mut().enumerate() {
        s.with_view(k, |v| m.update(v));
    }
    // It goes down on tick 991. Its grace is 60 ticks, so a lob launched
    // before 1011 would be wasted.
    let mut fired = Vec::new();
    for tick in 991..1030 {
        s.tick = tick;
        s.see(1, foe, SizeClass::M, UnitState::Stunned);
        for (k, m) in memory.iter_mut().enumerate() {
            for shot in s.battery(k, m) {
                assert_eq!(shot.target, Some(ContactId(1)));
                assert_eq!(shot.aim, Aim::Point(foe));
                fired.push((tick, k));
            }
        }
        assert_eq!(memory[0].words(), memory[1].words(), "tick {tick}");
    }
    assert_eq!(fired.len(), 1, "{fired:?}");
    assert_eq!(fired[0].0, 991 + 60 - LOB_FLIGHT);
}

/// A lob takes in friends as well as enemies: none is sent at an enemy with
/// two friends beside it.
#[test]
fn no_lob_lands_among_friends() {
    let foe = Vec2::new(600.0, 450.0);
    let mut s = Scene::new(&[
        at(GUN, 300.0, 450.0),
        at(GUARD, 610.0, 450.0),
        at(GUARD, 600.0, 460.0),
    ]);
    s.see(1, foe, SizeClass::M, ACTIVE);
    assert!(s.battery(0, &mut Memory::default()).is_empty());
    let mut alone = Scene::new(&[at(GUN, 300.0, 450.0)]);
    alone.see(1, foe, SizeClass::M, ACTIVE);
    assert_eq!(alone.battery(0, &mut Memory::default()).len(), 1);
}

/// A beam is held while a friend stands in the way, a stunned one included:
/// it no longer reports where it is, but it has not moved.
#[test]
fn a_beam_is_held_for_a_friend_in_the_way() {
    let mut s = Scene::new(&[at(GUARD, 300.0, 450.0), at(GUARD, 380.0, 452.0)]);
    s.see(1, Vec2::new(450.0, 450.0), SizeClass::M, ACTIVE);
    let mut memory = Memory::default();
    let shots = |s: &Scene, m: &mut Memory| {
        s.with_view(0, |v| {
            m.update(v);
            m.beams(v).len()
        })
    };
    assert_eq!(shots(&s, &mut memory), 0);
    s.team[1].status = FriendStatus::Stunned { returns_on: 1100 };
    assert_eq!(shots(&s, &mut memory), 0);
    s.team[1].status = FriendStatus::Disabled { since: 1000 };
    assert_eq!(shots(&s, &mut memory), 1);
}

/// A gun moves for a shot that may be a lob, not for one that cannot be: an
/// S chassis has no room for one.
#[test]
fn only_a_possible_lob_is_dodged() {
    let from = Vec2::new(600.0, 450.0);
    for (size, dodge) in [(SizeClass::M, true), (SizeClass::S, false)] {
        let mut s = Scene::new(&[at(GUN, 300.0, 450.0)]);
        s.see(1, from, size, ACTIVE);
        s.picture.reveals.push(FiringReveal {
            tick: s.tick - 1,
            pos: from,
        });
        let mut memory = Memory::default();
        let moved = s.with_view(0, |v| {
            memory.update(v);
            memory.incoming(v, v.me.pos)
        });
        assert_eq!(moved, dodge, "{size:?}");
    }
}

/// With the default order and nothing known, every unit leaves its pad.
#[test]
fn without_a_coach_the_units_still_set_out() {
    let s = Scene::new(&[at(GUN, 195.0, 405.0), at(GUARD, 195.0, 495.0)]);
    for k in 0..2 {
        let mut unit = LongwatchUnit::new();
        let go = s.with_view(k, |v| unit.command(v, &mut NoDraws));
        assert!(go.target_speed > 0.0, "unit {k}");
    }
}

/// The opening sends each scout to a place of its own inside the field, and
/// everyone else to the staging point.
#[test]
fn the_opening_spreads_the_scouts() {
    let scout = (UnitKind::Scout, None);
    let mut s = Scene::new(&[
        at(scout, 195.0, 405.0),
        at(scout, 195.0, 435.0),
        at(scout, 195.0, 465.0),
        at(GUN, 195.0, 495.0),
    ]);
    s.tick = 0;
    let mut coach = LongwatchCoach::new(&CoachSetup {
        roster: &s.roster,
        arena: &s.arena,
        mechanics: &s.mechanics,
    });
    let standing = vec![Order::Scout(ScoutOrder::Recall); 4];
    let view = CoachView {
        tick: 0,
        team: &s.team,
        picture: &s.picture,
        arena: &s.arena,
        roster: &s.roster,
        mechanics: &s.mechanics,
        orders: &standing,
    };
    let mut slots = vec![None; 4];
    coach.orders(&view, &mut slots, &mut NoDraws);
    let places: Vec<Vec2> = slots[..3]
        .iter()
        .map(|o| match o {
            Some(Order::Scout(ScoutOrder::GoTo { point, keep_away })) => {
                assert!(keep_away);
                *point
            }
            other => panic!("not a scout order: {other:?}"),
        })
        .collect();
    for (n, p) in places.iter().enumerate() {
        assert!((0.0..=1400.0).contains(&p.x) && (0.0..=900.0).contains(&p.y));
        assert!(places[..n].iter().all(|q| q.dist(*p) > 150.0), "{places:?}");
    }
    assert!(matches!(slots[3], Some(Order::Unit(o)) if o.mode == mode::ATTACK));
}
