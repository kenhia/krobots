//! The sprint 001 replay and fairness tests (WI 5525): two teams that only
//! drive and look play a whole 6000-tick segment on Crossroads, and
//!
//! - the same seed and build give the same final state;
//! - listing the teams the other way round, reordering the engine's units
//!   before every tick, and reversing the field's gate and obstacle arrays
//!   give the same final state.
//!
//! "The same final state" is compared three ways: the state hash, every
//! unit and team summary, and each team's whole controller-visible picture
//! and every controller's state (N8).

use krobots_run::{play, report, Match, Shuffle};
use krobots_sim::reference;
use krobots_sim::segment::Segment;

fn the_match(seed: u64) -> Match {
    Match {
        seed,
        teams: vec![
            (1, 1, reference::balanced()),
            (2, 2, reference::scout_net()),
        ],
    }
}

fn assert_same(a: &Segment, b: &Segment, what: &str) {
    assert_eq!(a.units(), b.units(), "{what}: units");
    assert_eq!(a.teams(), b.teams(), "{what}: teams");
    for gate in [1, 2] {
        assert_eq!(a.picture(gate), b.picture(gate), "{what}: picture {gate}");
    }
    assert_eq!(
        a.controller_states(),
        b.controller_states(),
        "{what}: controllers"
    );
    assert_eq!(a.state_hash(), b.state_hash(), "{what}: hash");
}

#[test]
fn a_whole_segment_replays_identically_and_ignores_every_order() {
    let m = the_match(20261219);
    let first = play(&m, Shuffle::default()).unwrap();

    // The segment was played out and something happened in it.
    assert_eq!(first.tick(), 6000);
    for t in &first.teams() {
        assert_eq!(t.deployed, t.roster_units, "{t:?}");
        assert!(t.blocks > 0 && t.contacts > 0, "{t:?}");
    }
    assert!(first
        .units()
        .iter()
        .all(|u| !u.protected && u.energy.is_finite()));

    let again = play(&m, Shuffle::default()).unwrap();
    assert_same(&first, &again, "again");
    let shuffled = Shuffle {
        reverse_teams: true,
        unit_key: Some(0x5eed),
        ..Shuffle::default()
    };
    assert_same(&first, &play(&m, shuffled).unwrap(), "shuffled");
    let gates = Shuffle {
        reverse_gates: true,
        ..Shuffle::default()
    };
    assert_same(&first, &play(&m, gates).unwrap(), "gate array reversed");
    let obstacles = Shuffle {
        reverse_obstacles: true,
        ..Shuffle::default()
    };
    assert_same(
        &first,
        &play(&m, obstacles).unwrap(),
        "obstacle array reversed",
    );
}

#[test]
fn a_different_seed_or_gate_exchange_changes_the_segment_seed() {
    let a = krobots_run::setup(&the_match(1), Shuffle::default()).unwrap();
    let b = krobots_run::setup(&the_match(2), Shuffle::default()).unwrap();
    assert_ne!(a.seed(), b.seed());
    // N11, P3: two copies of the same named roster, distinct entrants,
    // gates exchanged. Only the entrant identities tell the two apart.
    let twins = |g1: u32, g2: u32| Match {
        seed: 1,
        teams: vec![
            (10, g1, reference::balanced()),
            (20, g2, reference::balanced()),
        ],
    };
    let c = krobots_run::setup(&twins(1, 2), Shuffle::default()).unwrap();
    let d = krobots_run::setup(&twins(2, 1), Shuffle::default()).unwrap();
    assert_ne!(c.seed(), d.seed());
}

/// N9: every result is labelled unmetered (ref-7 §6, Ken 2026-12-18), in
/// the record and in the binary's output.
#[test]
fn results_are_labelled_unmetered() {
    let m = the_match(3);
    let s = krobots_run::setup(&m, Shuffle::default()).unwrap();
    let r = report(&m, Shuffle::default(), &s);
    assert!(r.lines().any(|l| l == "compute: unmetered"), "{r}");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_krobots-run"))
        .args(["--seed", "3"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.lines().any(|l| l == "compute: unmetered"), "{text}");
}
