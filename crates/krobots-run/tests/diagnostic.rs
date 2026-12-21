//! The diagnostic path and result labels (sprint 008 checkpoint 2, D3 of
//! the checkpoint 1 review). Ruleset v12 §3.1 [council]: "Diagnostic
//! admission applies to the entire segment. A diagnostic segment produces
//! no official score or placement result, regardless of the rosters
//! entered. All other entry and field validity requirements still apply."

use krobots_run::records::records;
use krobots_run::{play, report, setup, Match, Shuffle, Status};
use krobots_sim::field::Field;
use krobots_sim::movement::MoveCommand;
use krobots_sim::reference;
use krobots_sim::segment::{Controller, Draws, Segment, TeamEntry, TeamProgram, UnitSetup, View};
use krobots_sim::unit::Rules;
use krobots_teams::Program;
use serde_json::Value;

fn the_match(gate1: &str, diagnostic: bool, ticks: Option<u32>) -> Match {
    let roster = |name: &str| {
        reference::rosters()
            .into_iter()
            .find(|r| r.name == name)
            .unwrap()
    };
    Match {
        seed: 5,
        teams: vec![(1, 1, roster(gate1)), (2, 2, roster("Scout net"))],
        hits: Vec::new(),
        hold_fire: false,
        programs: vec![Program::Wanderer, Program::Hunter],
        ticks,
        diagnostic,
    }
}

fn header(log: &str) -> Value {
    serde_json::from_str(log.lines().next().unwrap()).unwrap()
}

fn kind(log: &str, record: &str) -> Vec<Value> {
    log.lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v["record"] == record)
        .collect()
}

const SHUFFLES: [Shuffle; 3] = [
    Shuffle {
        reverse_teams: true,
        unit_key: Some(0xd1a6),
        reverse_gates: false,
        reverse_obstacles: false,
    },
    Shuffle {
        reverse_teams: false,
        unit_key: None,
        reverse_gates: true,
        reverse_obstacles: false,
    },
    Shuffle {
        reverse_teams: false,
        unit_key: None,
        reverse_gates: false,
        reverse_obstacles: true,
    },
];

/// A diagnostic run with two armed entries is labelled diagnostic in the
/// report and the result log, from start to finish, and is never official;
/// the same match entered competitively is official once it ends and
/// unfinished before. Every reordering writes the same log, byte for byte.
///
/// Catches: a label taken from the rosters (two armed rosters would read
/// "official"), a label taken from the command line rather than the
/// segment, an unfinished competitive run reported as official, and a log
/// that depends on team, unit, gate or obstacle order.
#[test]
fn a_diagnostic_run_with_armed_entries_is_never_official() {
    for (diagnostic, unfinished, done) in [
        (true, Status::Diagnostic, Status::Diagnostic),
        (false, Status::Unfinished, Status::Official),
    ] {
        let m = the_match("Balanced", diagnostic, Some(300));
        let mut s = setup(&m, Shuffle::default()).unwrap();
        assert_eq!(s.is_diagnostic(), diagnostic);
        for _ in 0..10 {
            s.step();
        }
        assert_eq!(Status::of(&s), unfinished);
        assert_eq!(header(&records(&s))["result"], unfinished.name());
        assert!(kind(&records(&s), "ending").is_empty());
        let r = report(&m, Shuffle::default(), &s);
        assert!(
            r.lines()
                .any(|l| l == format!("score: {}", unfinished.score_line())),
            "{r}"
        );
        let s = play(&m, Shuffle::default()).unwrap();
        assert_eq!(Status::of(&s), done);
        assert_eq!(s.scored(), !diagnostic);
        let log = records(&s);
        let h = header(&log);
        assert_eq!(h["result"], done.name());
        assert_eq!(h["diagnostic"], diagnostic);
        assert_eq!(kind(&log, "ending").len(), 1);
        let r = report(&m, Shuffle::default(), &s);
        assert!(
            r.lines()
                .any(|l| l == format!("score: {}", done.score_line())),
            "{r}"
        );
        for shuffle in SHUFFLES {
            assert_eq!(
                records(&play(&m, shuffle).unwrap()),
                log,
                "{diagnostic} {shuffle:?}"
            );
        }
    }
    assert_ne!(Status::Diagnostic.name(), Status::Official.name());
    assert_ne!(Status::Unfinished.name(), Status::Official.name());
}

/// Unarmed wall plays only through the diagnostic path. Its team leaves
/// contention on tick 0 with all 24 units unarmed and their full value
/// (ruleset v12 §9.5 [council]), Scout net is the lone contender, and every
/// reordering writes the same log, exact fractions included.
///
/// Catches: a competitive setup that admits it, an elimination record that
/// omits waiting units or rounds their value, and an order-dependent log.
#[test]
fn unarmed_wall_plays_diagnostically_and_is_recorded_exactly() {
    let refused = setup(&the_match("Unarmed wall", false, None), Shuffle::default());
    assert!(refused.is_err());
    let m = the_match("Unarmed wall", true, Some(200));
    let s = play(&m, Shuffle::default()).unwrap();
    assert_eq!(Status::of(&s), Status::Diagnostic);
    let log = records(&s);
    let eliminations = kind(&log, "elimination");
    assert_eq!(eliminations.len(), 1, "{log}");
    let e = &eliminations[0];
    assert_eq!(
        (&e["gate"], &e["tick"], &e["unarmed_units"], &e["friendly"]),
        (&1.into(), &0.into(), &24.into(), &false.into())
    );
    let price: u64 = (0..24)
        .map(|k| u64::from(s.unit_spec(1, k).unwrap().price))
        .sum();
    assert_eq!(e["unarmed_value"], price.to_string());
    let ending = &kind(&log, "ending")[0];
    assert_eq!(ending["contenders"], serde_json::json!([2]));
    let ends = kind(&log, "team_end");
    assert_eq!(ends.len(), 2);
    for shuffle in SHUFFLES {
        assert_eq!(records(&play(&m, shuffle).unwrap()), log, "{shuffle:?}");
    }
}

struct Panicking;
impl Controller for Panicking {
    fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
        panic!("a deliberate fault");
    }
}
struct Faulty;
impl TeamProgram for Faulty {
    fn name(&self) -> &str {
        "faulty"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(Panicking)
    }
}

/// A failure takes precedence over every other label, diagnostic
/// included: a failed run supplies no result (ruleset v11 §8, T15).
///
/// Catches: a diagnostic label that hides a failure.
#[test]
fn a_failure_outranks_the_diagnostic_label() {
    let team = |gate: u32| TeamEntry {
        entrant: u64::from(gate),
        gate,
        roster: reference::balanced(),
        program: Box::new(Faulty),
    };
    let mut s = Segment::diagnostic(
        Rules::ref9(),
        Field::crossroads(),
        vec![team(1), team(2)],
        3,
    )
    .unwrap();
    while !s.finished() {
        s.step();
    }
    assert!(s.failure().is_some() && s.is_diagnostic());
    assert_eq!(Status::of(&s), Status::Failed);
    assert_eq!(header(&records(&s))["result"], "failed");
}

/// The binary refuses Unarmed wall without `--diagnostic` (it is not a
/// competitive entry), plays it with the flag, and labels the result; its
/// help marks the roster as diagnostic only.
///
/// Catches: a binary that plays a diagnostic roster as if competitive, or
/// that loses the label on the way to the report.
#[test]
fn the_runner_needs_diagnostic_for_unarmed_wall() {
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_krobots-run"))
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["--gate1", "Unarmed wall", "--ticks", "5"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("--diagnostic") && err.contains("§3.1"),
        "{err}"
    );
    assert!(out.stdout.is_empty());
    let out = run(&["--gate1", "Unarmed wall", "--ticks", "5", "--diagnostic"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.lines()
            .any(|l| l == format!("score: {}", Status::Diagnostic.score_line())),
        "{text}"
    );
    let out = run(&["--ticks", "5", "--diagnostic"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("score: diagnostic"),
        "two armed entries: {text}"
    );
    let help = String::from_utf8_lossy(&run(&["--help"]).stdout).to_string();
    assert!(
        help.contains("Unarmed wall (diagnostic only: needs --diagnostic)"),
        "{help}"
    );
    assert!(
        help.contains("Armed wall, "),
        "competitive, unmarked: {help}"
    );
}

/// Credits in the result log are exact fractions, not rounded or integral
/// (E3 of the checkpoint 2 review). Seed 109 (Wanderer with Balanced
/// against Hunter with Scout net, the scored replay fixture since sprint
/// 009; seed 12 until then) ends with gate 1 the sole survivor, whose
/// hostile credit before the first elimination is 1775/2 and on that tick
/// 53/2.
///
/// Catches: credit written as a float, a rounded decimal or an integer.
#[test]
fn the_result_log_writes_credit_as_exact_fractions() {
    let m = Match {
        seed: 109,
        ..the_match("Balanced", false, None)
    };
    let log = records(&play(&m, Shuffle::default()).unwrap());
    let ending = &kind(&log, "ending")[0];
    let survivor = &ending["survivor"];
    assert_eq!(survivor["gate"], 1);
    assert_eq!(survivor["credit_before_first_elimination"], "1775/2");
    assert_eq!(survivor["credit_on_first_elimination"], "53/2");
}
