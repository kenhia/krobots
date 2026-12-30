use std::process::Command;

fn round(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_krobots-run"))
        .arg("round")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn round_is_a_separate_command() {
    let help = round(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--assignment"));
}

#[test]
fn swapped_gates_keep_the_entrant_identities() {
    // Development seed 1119, full programs on gates 1 and 2. The existing
    // runner supplies an independent gate-to-entrant mapping for the replay.
    use krobots_run::{play, report, Match, Shuffle};
    use krobots_sim::council;
    use krobots_teams::Program;
    let m = Match {
        seed: 1119,
        teams: vec![(2, 1, council::switchback()), (1, 2, council::longwatch())],
        programs: vec![Program::Switchback, Program::Longwatch],
        hits: vec![],
        hold_fire: false,
        diagnostic: false,
        ticks: None,
    };
    let s = play(&m, Shuffle::default()).unwrap();
    let out = round(&[
        "--seed",
        "1119",
        "--team",
        "2:switchback@Switchback",
        "--team",
        "1:longwatch@Longwatch",
        "--assignment",
        "2,1",
    ]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains(&report(&m, Shuffle::default(), &s)));
    assert!(!text.contains("placement "));
    let lines: Vec<_> = text
        .lines()
        .filter(|l| l.starts_with("exact entrant"))
        .collect();
    let scores = s.scores();
    assert!(lines[0].ends_with(&format!(" raw {}", scores[1].raw())));
    assert!(lines[1].ends_with(&format!(" raw {}", scores[0].raw())));
    assert_ne!(scores[0].raw(), scores[1].raw());
}

#[test]
fn reject_invalid_rounds_before_play() {
    for (args, message) in [
        (vec!["--team", "1:hunter@Balanced"], "duplicate entrant"),
        (vec!["--gates", "1,1"], "duplicate gate"),
        (vec!["--gates", "1,4"], "unknown gate"),
        (vec!["--gates", "2"], "too few"),
        (vec!["--jobs", "0"], "positive"),
        (vec!["--diagnostic"], "unknown"),
        (vec!["--ticks", "1"], "unknown"),
        (vec!["--team", "3:hunter@Unarmed wall"], "diagnostic"),
        (vec!["--assignment", "2,2"], "invalid assignment"),
        (
            vec!["--gates", "1,2", "--assignment", "1,3"],
            "invalid assignment",
        ),
        (vec!["--records", "unused"], "requires --assignment"),
    ] {
        let mut base = vec![
            "--seed",
            "1119",
            "--team",
            "1:longwatch@Longwatch",
            "--team",
            "2:switchback@Switchback",
        ];
        base.extend(args);
        let out = round(&base);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(message), "{base:?}: {err}");
    }
}
