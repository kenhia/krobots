//! The sprint 001 replay and fairness tests (WI 5525): two teams that only
//! drive and look play a whole 6000-tick segment on Crossroads, and
//!
//! - the same seed and build give the same final state;
//! - listing the teams the other way round and reordering the engine's
//!   units before every tick give the same final state.

use krobots_run::{play, Match, Shuffle};
use krobots_sim::reference;

fn the_match(seed: u64) -> Match {
    Match {
        seed,
        teams: vec![(1, reference::balanced()), (2, reference::scout_net())],
    }
}

#[test]
fn a_whole_segment_replays_identically_and_ignores_team_and_unit_order() {
    let m = the_match(20261219);
    let first = play(&m, Shuffle::default()).unwrap();
    let again = play(&m, Shuffle::default()).unwrap();
    let shuffled = play(
        &m,
        Shuffle {
            reverse_teams: true,
            unit_key: Some(0x5eed),
        },
    )
    .unwrap();

    // The segment was played out and something happened in it.
    assert_eq!(first.tick(), 6000);
    let teams = first.teams();
    for t in &teams {
        assert_eq!(t.deployed, t.roster_units, "{t:?}");
        assert!(t.blocks > 0 && t.contacts > 0, "{t:?}");
    }
    let start_ok = first
        .units()
        .iter()
        .filter(|u| !u.protected && u.energy.is_finite())
        .count();
    assert_eq!(start_ok, first.units().len());

    assert_eq!(first.state_hash(), again.state_hash());
    assert_eq!(first.units(), again.units());
    assert_eq!(first.state_hash(), shuffled.state_hash());
    assert_eq!(first.units(), shuffled.units());
    assert_eq!(first.teams(), shuffled.teams());
}

#[test]
fn a_different_seed_changes_the_segment_seed() {
    let a = krobots_run::setup(&the_match(1), Shuffle::default()).unwrap();
    let b = krobots_run::setup(&the_match(2), Shuffle::default()).unwrap();
    assert_ne!(a.seed(), b.seed());
}
