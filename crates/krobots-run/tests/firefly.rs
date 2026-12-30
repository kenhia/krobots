//! The new competitor must play through the same paths as any other team.
use krobots_run::{play, Match, Shuffle, Status};
use krobots_sim::{council, reference};
use krobots_teams::Program;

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
