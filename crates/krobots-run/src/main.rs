//! `krobots-run`: plays one headless Crossroads segment with the
//! drive, look and shoot test team and prints the result record (see
//! [`krobots_run::report`]), ending with the final-state hash replay
//! compares.
//!
//! ```text
//! krobots-run [--seed N] [--gate1 ROSTER] [--gate2 ROSTER] [--shuffle KEY]
//!             [--reverse-gates] [--reverse-obstacles] [--scripted-hits]
//! ```
//!
//! Rosters are the reference rosters, by name; the team at gate 1 is
//! entrant 1 and the team at gate 2 entrant 2. `--shuffle` lists the teams
//! in reverse and reorders the engine's units before every tick;
//! `--reverse-gates` and `--reverse-obstacles` reverse the field's arrays.
//! None of them may change the hash. `--scripted-hits` plays
//! [`krobots_run::demo_hits`], the life-cycle demonstration; it names roster
//! positions of Balanced and Scout net, so any other pairing is refused.

use krobots_run::{play, report, Match, Shuffle};
use krobots_sim::reference;
use std::process::ExitCode;

const USAGE: &str = "krobots-run [--seed N] [--gate1 ROSTER] [--gate2 ROSTER] [--shuffle KEY] [--reverse-gates] [--reverse-obstacles] [--scripted-hits]";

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
    let mut seed = 1u64;
    let mut gate1 = "Balanced".to_string();
    let mut gate2 = "Scout net".to_string();
    let mut shuffle = Shuffle::default();
    let mut scripted = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--seed" => seed = value()?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--gate1" => gate1 = value()?,
            "--gate2" => gate2 = value()?,
            "--shuffle" => {
                let key = value()?.parse().map_err(|e| format!("--shuffle: {e}"))?;
                shuffle.reverse_teams = true;
                shuffle.unit_key = Some(key);
            }
            "--reverse-gates" => shuffle.reverse_gates = true,
            "--reverse-obstacles" => shuffle.reverse_obstacles = true,
            "--scripted-hits" => scripted = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                let names: Vec<String> = reference::rosters().into_iter().map(|r| r.name).collect();
                println!("rosters: {}", names.join(", "));
                return Ok(());
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let roster = |name: &str| {
        reference::rosters()
            .into_iter()
            .find(|r| r.name == name)
            .ok_or(format!("no reference roster named {name:?}"))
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
    };
    let start = std::time::Instant::now();
    let s = play(&m, shuffle).map_err(|e| format!("setup refused: {e:?}"))?;
    let elapsed = start.elapsed();
    print!("{}", report(&m, shuffle, &s));
    eprintln!("wall time: {elapsed:.2?}");
    Ok(())
}
