//! Exercise the actual Pharos lineup through the public runner.
use krobots_run::{play, Match, Shuffle, Status};
use krobots_sim::council;
use krobots_sim::orders::{mode, Order, ScoutOrder, Target};
use krobots_sim::segment::BeamOutcome;
use krobots_teams::Program;

#[test]
fn opening_scout_pairs_leave_the_central_lane_clear() {
    let game = Match {
        seed: 1105,
        teams: vec![(1, 1, council::pharos()), (2, 3, council::longwatch())],
        programs: vec![Program::Pharos, Program::Longwatch],
        hits: vec![],
        hold_fire: false,
        diagnostic: false,
        ticks: Some(1),
    };
    let segment = play(&game, Shuffle::default()).unwrap();
    let mut lanes = Vec::new();
    for r in segment.order_records().iter().filter(|r| r.gate == 1) {
        if let Order::Scout(ScoutOrder::GoTo { point, keep_away }) = r.order {
            assert!(keep_away);
            lanes.push(point.y);
        }
    }
    // Gate 1 looks along the horizontal midline of Crossroads.
    lanes.sort_by(f64::total_cmp);
    assert_eq!(lanes.len(), 6);
    assert!(lanes.windows(2).all(|w| w[0] < w[1]));
    for i in 0..3 {
        assert!(lanes[i] < 450.);
        assert_eq!(lanes[i] + lanes[5 - i], 900.);
    }
}

#[test]
fn pharos_can_fire_beyond_sensor_range_and_order_a_retreat() {
    let m = Match {
        seed: 1101,
        teams: vec![(1, 1, council::pharos()), (2, 2, council::switchback())],
        programs: vec![Program::Pharos, Program::Switchback],
        hits: vec![],
        hold_fire: false,
        diagnostic: false,
        ticks: None,
    };
    let a = play(&m, Shuffle::default()).unwrap();
    assert_eq!(Status::of(&a), Status::Official);
    assert!(a.units().iter().all(|u| u.command_faults == 0));
    assert!(a.teams().iter().all(|t| t.coach_faults.is_empty()));
    // Check both ranges. A target beyond 220 m is
    // outside even the Keeper's mast range from the firing position.
    assert!(a.shots().iter().any(|s| {
        s.gate == 1
            && s.emitter == 0
            && s.roster_index != 7
            && matches!(s.outcome, BeamOutcome::Hit { distance, .. } if distance > 290.)
    }));
    assert!(a.shots().windows(3).any(|burst| {
        burst.iter().enumerate().all(|(i, s)| {
            s.gate == 1
                && s.roster_index == burst[0].roster_index
                && s.tick == burst[0].tick
                && s.emitter == i + 1
                && matches!(s.outcome, BeamOutcome::Hit { distance, .. } if distance < 150.)
        })
    }));
    assert!(a.order_records().iter().any(|r| {
        r.gate == 1
            && matches!(r.order, Order::Unit(o)
            if o.mode == mode::RETREAT && matches!(o.target, Some(Target::Enemy(_))))
    }));
    let b = play(
        &m,
        Shuffle {
            reverse_teams: true,
            reverse_gates: true,
            reverse_obstacles: true,
            unit_key: Some(198),
        },
    )
    .unwrap();
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.scores(), b.scores());
}

#[test]
fn keeper_waits_for_a_crossing_scout_and_tracks_stun_grace() {
    use krobots_sim::catalogue::SizeClass;
    use krobots_sim::geom::{Rect, Vec2};
    use krobots_sim::orders::UnitOrder;
    use krobots_sim::segment::{
        Arena, Draws, FriendStatus, FriendlyReport, Mechanics, OwnUnit, RosterEntry, UnitSetup,
        View,
    };
    use krobots_sim::sensing::{ContactId, Observation, Picture, TeamLabel, UnitState};
    use krobots_sim::unit::Rules;
    struct NoDraws;
    impl Draws for NoDraws {
        fn next_u64(&mut self) -> u64 {
            panic!("unexpected draw")
        }
        fn unit_f64(&mut self) -> f64 {
            panic!("unexpected draw")
        }
    }
    let rules = Rules::ref9();
    let units = rules.build_roster(&council::pharos()).unwrap().units;
    let mechanics = Mechanics {
        catalogue: rules.catalogue,
        params: rules.params,
        movement: rules.movement,
    };
    let pos = Vec2::new(100., 200.);
    let arena = Arena {
        width: 800.,
        height: 400.,
        gate: Rect::from_corners(Vec2::default(), Vec2::new(60., 80.)),
        inward: 0.,
        teams: 2,
    };
    let roster: Vec<_> = units
        .into_iter()
        .enumerate()
        .map(|(roster_index, spec)| RosterEntry {
            roster_index,
            spec,
            pad: pos,
            deploys_on: 0,
        })
        .collect();
    let spec = &roster[7].spec;
    let mut keeper = Program::Pharos.build(false).controller(&UnitSetup {
        roster_index: 7,
        spec,
        roster: &roster,
        arena: &arena,
        mechanics: &mechanics,
    });
    let me = OwnUnit {
        roster_index: 7,
        pos,
        heading: 0.,
        speed: 0.,
        velocity: Vec2::default(),
        energy: 600.,
        protected: false,
        ip: 7,
        pad: pos,
    };
    let mut team: Vec<_> = roster
        .iter()
        .map(|r| FriendlyReport {
            roster_index: r.roster_index,
            pad: pos,
            status: FriendStatus::Disabled { since: 1 },
        })
        .collect();
    let active = |pos, velocity, ready, ip, energy| FriendStatus::Active {
        pos,
        heading: 0.,
        velocity,
        ip,
        energy,
        protected: false,
        ready,
    };
    team[7].status = active(pos, Vec2::default(), vec![0], me.ip, me.energy);
    let mut picture = Picture {
        contacts: vec![],
        obstacles: vec![],
        gates: vec![],
        pads: vec![],
        teams_seen: 1,
        reveals: vec![],
        hit_reports: vec![],
        broadcasts: vec![],
    };
    let mut requests = |tick, scout_y, state| {
        team[0].status = active(Vec2::new(180., scout_y), Vec2::new(0., 3.), vec![], 1, 100.);
        picture.contacts = vec![Observation {
            contact: ContactId(1),
            pos: Vec2::new(300., 200.),
            velocity: Vec2::default(),
            size: SizeClass::L,
            team: TeamLabel(1),
            state,
            tick,
        }];
        let v = View {
            tick,
            me,
            spec,
            team: &team,
            picture: &picture,
            arena: &arena,
            roster: &roster,
            mechanics: &mechanics,
            results: &[],
            order: &Order::Unit(UnitOrder::new(mode::HOLD, pos)),
            refused: None,
        };
        keeper.command(&v, &mut NoDraws);
        keeper.fire(&v, &mut NoDraws).len()
    };
    let live = UnitState::Active { protected: false };
    assert_eq!(requests(100, 196., live), 0);
    assert_eq!(requests(104, 208., live), 1);
    // The gunner missed observations during a gap. A second stun may
    // have begun, so it starts counting again from the fresh sighting.
    assert_eq!(requests(110, 230., UnitState::Stunned), 0);
    for t in 180..240 {
        assert_eq!(requests(t, 230., UnitState::Stunned), 0);
    }
    assert_eq!(requests(240, 230., UnitState::Stunned), 1);
}
