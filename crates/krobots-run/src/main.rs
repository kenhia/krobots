//! `krobots-run`: plays one headless Crossroads segment with the
//! drive-and-look team and prints what ruleset §10.3 says a result records,
//! plus the final-state hash replay compares.
//!
//! ```text
//! krobots-run [--seed N] [--gate1 ROSTER] [--gate2 ROSTER] [--shuffle KEY]
//! ```
//!
//! Rosters are the reference rosters, by name. `--shuffle` lists the teams
//! in reverse and reorders the engine's units before every tick: the hash
//! must not change.

use krobots_run::{play, Match, Shuffle, BUILD};
use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::reference;
use krobots_sim::RULES_VERSION;
use std::process::ExitCode;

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
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--seed" => seed = value()?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--gate1" => gate1 = value()?,
            "--gate2" => gate2 = value()?,
            "--shuffle" => {
                let key = value()?.parse().map_err(|e| format!("--shuffle: {e}"))?;
                shuffle = Shuffle {
                    reverse_teams: true,
                    unit_key: Some(key),
                };
            }
            "--help" | "-h" => {
                println!(
                    "krobots-run [--seed N] [--gate1 ROSTER] [--gate2 ROSTER] [--shuffle KEY]"
                );
                let names: Vec<String> = reference::rosters().into_iter().map(|r| r.name).collect();
                println!("rosters: {}", names.join(", "));
                return Ok(());
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let roster = |name: &str| {
        reference::rosters()
            .into_iter()
            .find(|r| r.name == name)
            .ok_or(format!("no reference roster named {name:?}"))
    };
    let m = Match {
        seed,
        teams: vec![(1, roster(&gate1)?), (2, roster(&gate2)?)],
    };
    let start = std::time::Instant::now();
    let s = play(&m, shuffle).map_err(|e| format!("setup refused: {e:?}"))?;
    let elapsed = start.elapsed();
    println!("build: {BUILD}");
    println!("rules: {RULES_VERSION}, configuration: {CONFIG_VERSION}");
    println!("field: Crossroads");
    println!("competition seed: {seed}");
    println!("segment seed: {:#018x}", s.seed());
    println!("shuffle: {shuffle:?}");
    for t in s.teams() {
        println!(
            "gate {}: roster {:?} ({} units, {} deployed), program {} v{}; picture: {} contacts, {} blocks, {} gates, {} pads",
            t.gate, t.roster, t.roster_units, t.deployed, t.program, t.version, t.contacts, t.blocks, t.gates, t.pads
        );
    }
    let faults: u32 = s.units().iter().map(|u| u.command_faults).sum();
    println!("ticks: {}, controller faults: {faults}", s.tick());
    println!("final state hash: {:#018x}", s.state_hash());
    eprintln!("wall time: {:.2?}", elapsed);
    Ok(())
}
