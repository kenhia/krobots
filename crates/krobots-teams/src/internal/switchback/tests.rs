//! Construct only public inputs. No simulator handle, or knowledge of a
//! particular field layout, is needed to exercise a decision.
use super::*;
use krobots_api::catalogue::{Catalogue, ComponentId};
use krobots_api::config::{MatchParams, MovementParams};
use krobots_api::geom::Rect;
use krobots_api::orders::{mode, Order, Target, UnitOrder};
use krobots_api::program::{
    CoachView, FriendStatus, FriendlyReport, Mechanics, OwnUnit, RosterEntry, View,
};
use krobots_api::random::Draws;
use krobots_api::sensing::{
    BlockShape, Broadcast, BroadcastCell, ContactId, FiringReveal, KnownObstacle, ObstacleId,
};
use krobots_api::unit::{Emitter, UnitKind, UnitSpec};

struct Fixed(u64);
impl Draws for Fixed {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
    fn unit_f64(&mut self) -> f64 {
        unreachable!()
    }
}

struct Scene {
    arena: Arena,
    mechanics: Mechanics,
    picture: Picture,
    team: Vec<FriendlyReport>,
    roster: Vec<RosterEntry>,
    orders: Vec<Order>,
}

fn active(pos: Vec2, energy: f64) -> FriendStatus {
    FriendStatus::Active {
        pos,
        heading: 0.0,
        velocity: Vec2::default(),
        ip: 2,
        energy,
        protected: false,
        ready: vec![0, 0],
    }
}

fn contact(id: u32, pos: Vec2) -> Observation {
    Observation {
        contact: ContactId(id),
        pos,
        velocity: Vec2::default(),
        size: SizeClass::M,
        team: TeamLabel(1),
        state: UnitState::Active { protected: false },
        tick: 100,
    }
}

impl Scene {
    fn new() -> Self {
        let arena = Arena {
            width: 800.0,
            height: 600.0,
            gate: Rect::from_corners(Vec2::new(0.0, 200.0), Vec2::new(150.0, 400.0)),
            inward: 0.0,
            teams: 2,
        };
        let mechanics = Mechanics {
            catalogue: Catalogue::ref9(),
            params: MatchParams::ref9(),
            movement: MovementParams::ref9(),
        };
        let (_, beam) = mechanics
            .catalogue
            .beams()
            .find(|(id, _)| *id == ComponentId::B1)
            .unwrap();
        let spec = UnitSpec {
            name: "Runner".into(),
            kind: UnitKind::Custom,
            size: SizeClass::S,
            price: 80,
            parts_price: 80,
            radius: 5.0,
            mass: 84.0,
            thrust: 140.0,
            slots_used: 4,
            slots_total: 4,
            ip: 2,
            energy_capacity: 100.0,
            recharge: 0.5,
            sensors: vec![],
            emitters: vec![Emitter::Beam(ComponentId::B1, beam); 2],
            reboots: 1,
            reboot_ticks: 150,
            stun_grace_ticks: 60,
            top_speed: 10.0 / 3.0,
            acceleration: 2.0 / 9.0,
            reverse_speed: 5.0 / 3.0,
            turn_rate: 0.30,
            energy_per_metre: 0.336,
        };
        let picture = Picture {
            contacts: vec![],
            obstacles: vec![],
            gates: vec![],
            pads: vec![],
            teams_seen: 1,
            reveals: vec![],
            hit_reports: vec![],
            broadcasts: vec![],
        };
        let mut s = Self {
            arena,
            mechanics,
            picture,
            roster: vec![],
            orders: vec![],
            team: vec![],
        };
        for i in 0..9 {
            let pad = Vec2::new(125.0 - 30.0 * (i / 4) as f64, 255.0 + 30.0 * (i % 4) as f64);
            let mut design = spec.clone();
            if matches!(i, 0 | 1 | 4 | 5) {
                design.size = SizeClass::M;
            }
            s.roster.push(RosterEntry {
                roster_index: i,
                spec: design,
                pad,
                deploys_on: 2 * i as u32,
            });
            s.team.push(FriendlyReport {
                roster_index: i,
                pad,
                status: active(pad, 100.0),
            });
            s.orders.push(Order::Unit(UnitOrder::new(mode::HOLD, pad)));
        }
        s.team[2].status = active(Vec2::new(200.0, 300.0), 100.0);
        s
    }

    fn pilot(&self) -> View<'_> {
        let FriendlyReport {
            status: FriendStatus::Active { pos, energy, .. },
            pad,
            ..
        } = &self.team[2]
        else {
            unreachable!()
        };
        View {
            tick: 100,
            me: OwnUnit {
                roster_index: 2,
                pos: *pos,
                heading: 0.0,
                speed: 0.0,
                velocity: Vec2::default(),
                energy: *energy,
                protected: false,
                ip: 2,
                pad: *pad,
            },
            team: &self.team,
            spec: &self.roster[2].spec,
            arena: &self.arena,
            roster: &self.roster,
            mechanics: &self.mechanics,
            picture: &self.picture,
            results: &[],
            order: &self.orders[2],
            refused: None,
        }
    }

    fn call(&mut self, c: &mut coach::Captain, tick: u32) {
        let v = CoachView {
            tick,
            team: &self.team,
            arena: &self.arena,
            orders: &self.orders,
            roster: &self.roster,
            mechanics: &self.mechanics,
            picture: &self.picture,
        };
        let mut slots = vec![None; self.team.len()];
        c.orders(&v, &mut slots, &mut Fixed(0));
        for (old, new) in self.orders.iter_mut().zip(slots) {
            if let Some(new) = new {
                *old = new;
            }
        }
    }
    fn order(&self, i: usize) -> UnitOrder {
        let Order::Unit(o) = self.orders[i] else {
            unreachable!()
        };
        o
    }
}

#[test]
fn default_leaves_home_investigates_and_fires_both_beams() {
    let mut s = Scene::new();
    let mut pilot = controller::Pilot::default();
    let mut rng = Fixed(0);
    assert!(pilot.command(&s.pilot(), &mut rng).target_speed > 0.0);
    s.picture.broadcasts.push(Broadcast {
        tick: 100,
        teams: vec![
            (TeamLabel(0), vec![BroadcastCell { row: 1, column: 1 }]),
            (TeamLabel(1), vec![BroadcastCell { row: 3, column: 2 }]),
        ],
    });
    assert!(pilot.command(&s.pilot(), &mut rng).turn < 0.0);
    s.picture.reveals.push(FiringReveal {
        tick: 99,
        pos: Vec2::new(300.0, 265.0),
    });
    assert!(pilot.command(&s.pilot(), &mut rng).turn > 0.0);
    s.picture.contacts.push(contact(2, Vec2::new(300.0, 300.0)));
    let v = s.pilot();
    pilot.command(&v, &mut rng);
    let fire = pilot.fire(&v, &mut rng);
    assert_eq!(fire.iter().map(|r| r.emitter).collect::<Vec<_>>(), [0, 1]);
    let mut protected = v;
    protected.me.protected = true;
    assert!(pilot.fire(&protected, &mut rng).is_empty());
}

#[test]
fn a_friend_in_the_lane_cancels_the_shot_and_energy_limits_the_volley() {
    let mut s = Scene::new();
    let mut pilot = controller::Pilot::default();
    let mut rng = Fixed(0);
    s.picture.contacts.push(contact(2, Vec2::new(300.0, 300.0)));
    s.team[0].status = active(Vec2::new(245.0, 300.0), 100.0);
    pilot.command(&s.pilot(), &mut rng);
    assert!(pilot.fire(&s.pilot(), &mut rng).is_empty());
    s.team[0].status = FriendStatus::Stunned { returns_on: 180 };
    pilot.command(&s.pilot(), &mut rng);
    assert!(pilot.fire(&s.pilot(), &mut rng).is_empty());
    s.team[0].status = FriendStatus::Disabled { since: 100 };
    s.team[2].status = active(Vec2::new(200.0, 300.0), 15.0);
    pilot.command(&s.pilot(), &mut rng);
    assert_eq!(pilot.fire(&s.pilot(), &mut rng).len(), 1);
    if let FriendStatus::Active { ready, .. } = &mut s.team[2].status {
        *ready = vec![101, 101];
    }
    assert!(pilot.fire(&s.pilot(), &mut rng).is_empty());
}

#[test]
fn observed_stun_waits_for_the_first_estimated_finishing_tick() {
    let mut s = Scene::new();
    let mut pilot = controller::Pilot::default();
    let mut rng = Fixed(0);
    let mut enemy = contact(9, Vec2::new(290.0, 300.0));
    enemy.state = UnitState::Stunned;
    s.picture.contacts.push(enemy);
    for tick in [100, 158, 159] {
        s.picture.contacts[0].tick = tick;
        let mut v = s.pilot();
        v.tick = tick;
        pilot.command(&v, &mut rng);
        assert_eq!(!pilot.fire(&v, &mut rng).is_empty(), tick == 159);
    }
}

#[test]
fn captain_splits_concentrates_and_relieves_a_runner_until_recharged() {
    let mut s = Scene::new();
    let mut c = coach::Captain::new(9);
    s.call(&mut c, 0);
    assert_eq!(s.order(0).mode, SEARCH);
    assert!(s.order(0).waypoint.y < s.order(1).waypoint.y);
    let opening = c.replay_state();
    s.picture.contacts.push(contact(7, Vec2::new(340.0, 300.0)));
    s.call(&mut c, 100);
    assert_ne!(opening, c.replay_state());
    for i in [0, 1, 2, 8] {
        assert_eq!(s.order(i).target, Some(Target::Enemy(ContactId(7))));
        assert_eq!(s.order(i).mode, mode::ATTACK);
    }
    assert_ne!(s.order(0).waypoint, s.order(1).waypoint);
    for (t, e, mode) in [
        (120, 18.0, mode::RETREAT),
        (140, 48.0, mode::RETREAT),
        (160, 70.0, mode::ATTACK),
    ] {
        s.team[2].status = active(Vec2::new(200.0, 300.0), e);
        s.call(&mut c, t);
        assert_eq!(s.order(2).mode, mode);
    }
}

#[test]
fn a_distant_runner_needs_both_charge_and_time_to_join() {
    let mut s = Scene::new();
    let mut c = coach::Captain::new(9);
    s.picture.contacts.push(contact(3, Vec2::new(495.0, 300.0)));
    // 160 m to the firing line takes 48 ticks. Hold position and
    // observation age constant so only charge and time can change this.
    for (tick, energy, expected) in [
        (100, 60.0, STAGE),
        (120, 100.0, mode::ATTACK),
        (160, 100.0, STAGE),
        (200, 100.0, mode::ATTACK),
    ] {
        s.picture.contacts[0].tick = tick;
        s.team[2].status = active(Vec2::new(200.0, 300.0), energy);
        s.call(&mut c, tick);
        assert_eq!(s.order(2).mode, expected);
    }
}

#[test]
fn an_expired_approach_returns_to_local_decisions() {
    let mut s = Scene::new();
    let mut pilot = controller::Pilot::default();
    let mut rng = Fixed(0);
    let mut v = s.pilot();
    v.tick = 360;
    let free = pilot.command(&v, &mut rng);
    let mut search = UnitOrder::new(SEARCH, Vec2::new(275.0, 450.0));
    search.data[0] = 360;
    s.orders[2] = Order::Unit(search);
    let mut v = s.pilot();
    v.tick = 359;
    let mut other = controller::Pilot::default();
    assert_ne!(other.command(&v, &mut rng), free);
    v.tick = 360;
    assert_eq!(other.command(&v, &mut rng), free);
}

#[test]
fn a_new_discovery_changes_the_route_and_reusing_the_chart_is_exact() {
    let mut s = Scene::new();
    let mut chart = navigation::Chart::default();
    let a = Vec2::new(130.0, 250.0);
    let b = Vec2::new(350.0, 250.0);
    chart.survey(&s.picture, &s.arena, 5.0);
    assert_eq!(chart.steer(&s.arena, a, b, 5.0), b);
    let cell = (6, 6);
    s.picture.obstacles.push(KnownObstacle {
        id: ObstacleId(1),
        blocks: vec![(
            cell,
            BlockShape::Polygon(krobots_api::sensing::cell_square(cell).corners().to_vec()),
        )],
    });
    chart.survey(&s.picture, &s.arena, 5.0);
    assert!(!chart.clear(a, b, 0.01));
    let aim = chart.steer(&s.arena, a, b, 5.0);
    assert_ne!(aim, b);
    assert!(chart.clear(a, aim, 5.0));
    chart.steer(&s.arena, a, Vec2::new(390.0, 50.0), 5.0);
    assert_eq!(chart.steer(&s.arena, a, b, 5.0), aim);
}
