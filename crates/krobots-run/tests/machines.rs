//! Results do not depend on the machine (ruleset v12 §10.3; korg work item
//! 5617): whole segments, pinned as constants, that every platform must
//! reproduce.
//!
//! The other replay tests compare a build with itself, and so never saw
//! that Windows and Linux played the same seed differently. These figures
//! were made on 64-bit x86 Windows.
//!
//! **When to change a figure:** only when the rules, the configuration, the
//! scout controller, a test team or the maths changes *on purpose*, and its
//! version string with it. If this fails on one platform and passes on
//! another, something platform-dependent has come back: find it, do not
//! re-pin. `krobots_api::maths`' own tests say whether it is the maths.

use krobots_run::{play, Match, Shuffle};
use krobots_sim::reference;
use krobots_sim::scoring::show;
use krobots_sim::segment::EndReason::{self, FiringClosed, TickLimit};
use krobots_teams::Program;

struct Pin {
    seed: u64,
    reason: EndReason,
    last_tick: u32,
    /// The gate that took the last-team-standing bonus.
    bonus: Option<u32>,
    /// Raw scores, gate 1 and gate 2, to three places; the hash covers the
    /// exact fractions.
    raw: [&'static str; 2],
    hash: u64,
}

/// `krobots-run --seed N`: Wanderer (Balanced) against Hunter (Scout net),
/// with coached units, scouts, beams and lobs. Between them, both endings,
/// both teams winning, and every seed the replay tests rely on for its
/// behaviour.
const PINS: [Pin; 4] = [
    // The configured-tick-limit fixture of replay.rs.
    Pin {
        seed: 3,
        reason: FiringClosed,
        last_tick: 4601,
        bonus: Some(2),
        raw: ["426.317", "1694.583"],
        hash: 0xa20f_73f7_1744_bf8b,
    },
    // Plays to the tick limit.
    Pin {
        seed: 12,
        reason: TickLimit,
        last_tick: 5999,
        bonus: None,
        raw: ["601.533", "649.850"],
        hash: 0xf29e_f850_a344_0dee,
    },
    // Work item 5617's evidence: an early ending with a bonus on Windows,
    // the tick limit and no bonus on Linux.
    Pin {
        seed: 19,
        reason: FiringClosed,
        last_tick: 3805,
        bonus: Some(1),
        raw: ["1477.178", "271.156"],
        hash: 0xc2dc_8dee_1259_e375,
    },
    // Ends with lobs in flight after the elimination.
    Pin {
        seed: 109,
        reason: FiringClosed,
        last_tick: 3755,
        bonus: Some(1),
        raw: ["1486.778", "58.183"],
        hash: 0x1c62_0d24_9bfd_1c6b,
    },
];

#[test]
fn every_machine_plays_the_same_segments() {
    for pin in &PINS {
        let m = Match {
            seed: pin.seed,
            teams: vec![
                (1, 1, reference::balanced()),
                (2, 2, reference::scout_net()),
            ],
            hits: Vec::new(),
            hold_fire: false,
            programs: vec![Program::Wanderer, Program::Hunter],
            ticks: None,
            diagnostic: false,
        };
        let s = play(&m, Shuffle::default()).unwrap();
        let ending = s.ending().expect("ended");
        let raw: Vec<String> = s.scores().iter().map(|t| show(&t.raw(), 3)).collect();
        // One comparison, so that a failure shows all of it.
        assert_eq!(
            (
                pin.seed,
                ending.reason,
                ending.last_tick,
                ending.bonus.as_ref().map(|(gate, _)| *gate),
                raw,
                format!("{:#018x}", s.state_hash())
            ),
            (
                pin.seed,
                pin.reason,
                pin.last_tick,
                pin.bonus,
                pin.raw.map(String::from).to_vec(),
                format!("{:#018x}", pin.hash)
            )
        );
    }
}
