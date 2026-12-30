//! The new competitor must play through the same paths as any other team.
use krobots_run::{play, Match, Shuffle, Status};
use krobots_sim::metrics::Annotation;
use krobots_sim::orders::{mode, Order, Target};
use krobots_sim::{council, reference};
use krobots_teams::Program;

#[test]
fn the_mortar_can_finish_a_beam_stun() {
    use krobots_sim::{life::Life, segment::Weapon};
    let m = Match {
        seed: 1101,
        teams: vec![(1, 1, council::firefly()), (2, 2, council::longwatch())],
        programs: vec![Program::Firefly, Program::Longwatch],
        hits: vec![],
        hold_fire: false,
        diagnostic: false,
        ticks: None,
    };
    let s = play(&m, Shuffle::default()).unwrap();
    assert_eq!(Status::of(&s), Status::Official);
    // Require the stun to precede launch. A beam could also stun a
    // target while a lob aimed at an active unit was in flight.
    assert!(s.hits().iter().any(|h| {
        let Life::Stunned { since } = h.target_life else {
            return false;
        };
        h.firer_gate == 1
            && h.weapon == Weapon::Lob
            && h.target_gate == 2
            && h.valid
            && h.launch_tick > since
            && s.metrics().stuns.iter().any(|st| {
                st.gate == 2
                    && st.roster_index == h.target_roster_index
                    && st.tick == since
                    && st.beam
                    && !st.lob
                    && !st.friendly
            })
    }));
}

#[test]
fn firefly_plays_cleanly_under_reordering() {
    let m = Match {
        seed: 1101,
        teams: vec![(1, 1, council::firefly()), (2, 2, reference::balanced())],
        programs: vec![Program::Firefly, Program::Hunter],
        hits: vec![],
        hold_fire: false,
        diagnostic: false,
        ticks: Some(1200),
    };
    let a = play(&m, Shuffle::default()).unwrap();
    assert_eq!(Status::of(&a), Status::Official);
    assert!(a.units().iter().all(|u| u.command_faults == 0));
    assert!(a.teams().iter().all(|t| t.coach_faults.is_empty()));
    let firefly = &a.metrics().teams[&1];
    assert!(firefly.beams.valid > 0);
    assert!(firefly.lobs_launched > 0);
    let aims: Vec<_> = a
        .metrics()
        .annotations
        .iter()
        .filter(|(source, _)| source.gate == 1)
        .collect();
    assert_eq!(aims.len() as u64, firefly.lobs_launched);
    assert!(aims.iter().all(
        |(source, basis)| source.roster_index == 7 && matches!(basis, Annotation::Known { .. })
    ));
    // Both runners start in reserve and receive a contact to attack.
    for runner in [18, 19] {
        let orders: Vec<_> = a
            .order_records()
            .iter()
            .filter_map(|r| match r.order {
                Order::Unit(o) if r.gate == 1 && r.roster_index == runner => Some(o),
                _ => None,
            })
            .collect();
        assert_eq!(orders[0].mode, mode::ESCORT);
        assert!(orders
            .iter()
            .any(|o| o.mode == mode::ATTACK && matches!(o.target, Some(Target::Enemy(_)))));
    }
    let b = play(
        &m,
        Shuffle {
            reverse_teams: true,
            reverse_gates: true,
            reverse_obstacles: true,
            unit_key: Some(43),
        },
    )
    .unwrap();
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.scores(), b.scores());
}
