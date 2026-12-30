//! Longwatch plays whole segments by the rules: every order and request well
//! formed, and the same result however the engine's arrays are ordered.

use krobots_run::{play, Match, Shuffle};
use krobots_sim::{council, reference};
use krobots_teams::Program;

#[test]
fn longwatch_plays_cleanly_and_the_same_in_any_array_order() {
    let m = Match {
        seed: 1101,
        teams: vec![
            (1, 1, council::longwatch()),
            // A roster with every kind of unit, so that each role is played.
            (2, 2, reference::full_mixed()),
        ],
        hits: Vec::new(),
        hold_fire: false,
        programs: vec![Program::Longwatch; 2],
        ticks: Some(1500),
        diagnostic: false,
    };
    let a = play(&m, Shuffle::default()).unwrap();
    assert!(a.failure().is_none());
    assert!(a.units().iter().all(|u| u.command_faults == 0));
    assert!(a.teams().iter().all(|t| t.coach_faults.is_empty()));
    let b = play(
        &m,
        Shuffle {
            reverse_teams: true,
            unit_key: Some(7),
            reverse_gates: true,
            reverse_obstacles: true,
        },
    )
    .unwrap();
    assert_eq!(a.state_hash(), b.state_hash());
}
