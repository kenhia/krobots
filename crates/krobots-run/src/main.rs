//! `krobots-run`: plays one headless Crossroads segment between two teams
//! from `krobots-teams` and prints the result record (see
//! [`krobots_run::report`]), ending with the final-state hash replay
//! compares.
//!
//! ```text
//! krobots-run [--seed N] [--gate1 ROSTER] [--gate2 ROSTER]
//!             [--program1 PROGRAM] [--program2 PROGRAM] [--ticks N]
//!             [--shuffle KEY] [--reverse-gates] [--reverse-obstacles]
//!             [--scripted-hits] [--diagnostic] [--records FILE]
//! ```
//!
//! Choose a roster and a program separately for each gate. Gate 1 holds
//! entrant 1 and gate 2 holds entrant 2. The programs default to `wanderer`
//! and `hunter`. Use `--help` to list all programs and rosters. `--ticks` plays a
//! shorter segment than the configuration's 6000, for fixtures: it must be
//! between 1 and 6000, and the result records it as an override.
//! `--shuffle` lists the teams
//! in reverse and reorders the engine's units before every tick;
//! `--reverse-gates` and `--reverse-obstacles` reverse the field's arrays.
//! None of them may change the hash. `--scripted-hits` plays
//! [`krobots_run::demo_hits`], the life-cycle demonstration; it names roster
//! positions of Balanced and Scout net, so any other pairing is refused.
//! `--diagnostic` plays a diagnostic run (ruleset v12 §3.1): it admits
//! entirely unarmed rosters such as Unarmed wall, keeps every other check,
//! and its result is never official. Without it every entry needs an armed
//! unit. `--records FILE` writes the result log ([`krobots_run::records`]): every
//! team random draw and every coach order replacement, one JSON object per
//! line.

// Results are the same on every machine: the standard library's sines and
// their relatives are not, so `krobots_api::maths` replaces them (clippy.toml
// has the list). `forbid`, so that no `#[allow]` further in can lift it.
#![forbid(clippy::disallowed_methods)]

mod round_cli;

use krobots_run::{play, report_with, Match, Shuffle};
use krobots_sim::{council, reference};
use krobots_teams::Program;
use std::process::ExitCode;

const USAGE: &str = "krobots-run [--seed N] [--gate1 ROSTER] [--gate2 ROSTER] [--program1 PROGRAM] [--program2 PROGRAM] [--ticks N] [--shuffle KEY] [--reverse-gates] [--reverse-obstacles] [--scripted-hits] [--diagnostic] [--records FILE]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("krobots-run: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() == Some("round") {
        return round_cli::run(std::env::args().skip(2));
    }
    let mut seed = 1u64;
    let mut gate1 = "Balanced".to_string();
    let mut gate2 = "Scout net".to_string();
    let mut shuffle = Shuffle::default();
    let mut scripted = false;
    let mut programs = vec![Program::Wanderer, Program::Hunter];
    let mut ticks = None;
    let mut records: Option<String> = None;
    let mut diagnostic = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--seed" => seed = value()?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--gate1" => gate1 = value()?,
            "--gate2" => gate2 = value()?,
            "--program1" | "--program2" => {
                let name = value()?;
                let p = Program::named(&name).ok_or(format!(
                    "{a}: no program named {name:?} ({})",
                    Program::names()
                ))?;
                programs[usize::from(a == "--program2")] = p;
            }
            "--ticks" => {
                let n: u32 = value()?.parse().map_err(|e| format!("--ticks: {e}"))?;
                krobots_run::check_ticks(n)?;
                ticks = Some(n);
            }
            "--shuffle" => {
                let key = value()?.parse().map_err(|e| format!("--shuffle: {e}"))?;
                shuffle.reverse_teams = true;
                shuffle.unit_key = Some(key);
            }
            "--reverse-gates" => shuffle.reverse_gates = true,
            "--reverse-obstacles" => shuffle.reverse_obstacles = true,
            "--scripted-hits" => scripted = true,
            "--diagnostic" => diagnostic = true,
            "--records" => records = Some(value()?),
            "--help" | "-h" => {
                println!("{USAGE}");
                println!(
                    "krobots-run round --help   Play a full league round or replay one assignment."
                );
                let names: Vec<String> = council::fieldable()
                    .into_iter()
                    .map(|r| {
                        if reference::is_diagnostic(&r.name) {
                            format!("{} (diagnostic only: needs --diagnostic)", r.name)
                        } else {
                            r.name
                        }
                    })
                    .collect();
                println!("rosters: {}", names.join(", "));
                println!("programs: {}", Program::names());
                return Ok(());
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let roster = |name: &str| {
        let r = council::fieldable()
            .into_iter()
            .find(|r| r.name == name)
            .ok_or(format!("no roster named {name:?}"))?;
        if reference::is_diagnostic(name) && !diagnostic {
            return Err(format!(
                "{name} is a diagnostic roster with no armed unit, not a competitive entry \
                 (ruleset v12 §3.1); play it with --diagnostic"
            ));
        }
        Ok(r)
    };
    let hits = if scripted {
        krobots_run::demo_hits_for(&gate1, &gate2)?
    } else {
        Vec::new()
    };
    let m = Match {
        seed,
        teams: vec![(1, 1, roster(&gate1)?), (2, 2, roster(&gate2)?)],
        hits,
        hold_fire: scripted,
        programs,
        ticks,
        diagnostic,
    };
    let start = std::time::Instant::now();
    let s = play(&m, shuffle).map_err(|e| format!("setup refused: {e:?}"))?;
    let elapsed = start.elapsed();
    if let Some(path) = &records {
        std::fs::write(path, krobots_run::records::records(&s))
            .map_err(|e| format!("--records {path}: {e}"))?;
    }
    print!("{}", report_with(&m, shuffle, &s, records.as_deref()));
    eprintln!("wall time: {elapsed:.2?}");
    match s.failure() {
        Some(f) => Err(format!("the run failed on tick {}", f.tick)),
        None => Ok(()),
    }
}
