//! `krobots-eval`: plays a matrix of teams and writes what happened.
//!
//! ```text
//! krobots-eval --first ENTRY [--first ENTRY ...] --second ENTRY [...]
//!              --seeds FILE [--take N] [--frozen COMMIT]
//!              [--gates 1-2,1-3,2-3] [--ticks N] [--jobs N] --out DIR
//! ```
//!
//! An ENTRY is `PROGRAM[:VARIANT]@ROSTER`, for example
//! `hunter:opening-only@Balanced`; the variants are `autonomous`,
//! `opening-only` and `full` (the default). Every first team plays every
//! second team, on every seed and gate pair, in both gate assignments. The
//! first team is always entrant 1 and the second entrant 2.
//!
//! `--jobs` is the number of segments played at once (default: half the
//! logical processors). It changes nothing but the time.

// As in the library.
#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
#![forbid(unsafe_code)]

use krobots_eval::output::{entries, entry_line, header, SeedSource};
use krobots_eval::play::{default_threads, play};
use krobots_eval::round::Round;
use krobots_eval::schedule::{Entry, Schedule};
use krobots_eval::seeds::SeedList;
use krobots_sim::scoring::show;
use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "krobots-eval --first ENTRY [--first ENTRY ...] --second ENTRY [...] --seeds FILE [--take N] [--frozen COMMIT] [--gates 1-2,1-3,2-3] [--ticks N] [--jobs N] --out DIR
ENTRY is PROGRAM[:VARIANT]@ROSTER, e.g. hunter:opening-only@Balanced";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("krobots-eval: {e}");
            ExitCode::FAILURE
        }
    }
}

fn gate_pairs(s: &str) -> Result<Vec<(u32, u32)>, String> {
    s.split(',')
        .map(|p| {
            let (a, b) = p.split_once('-')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect::<Option<_>>()
        .ok_or(format!("--gates {s:?}: give pairs such as 1-2,1-3"))
}

fn run() -> Result<(), String> {
    let (mut first, mut second) = (Vec::new(), Vec::new());
    let mut seeds: Option<String> = None;
    let mut take = None;
    let mut frozen: Option<String> = None;
    let mut gates = vec![(1, 2), (1, 3), (2, 3)];
    let mut ticks = None;
    let mut threads = default_threads();
    let mut out: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        let count = |v: String| match v.parse::<usize>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(format!("{a} {v:?}: a whole number above zero")),
        };
        match a.as_str() {
            "--first" => first.push(Entry::parse(&value()?)?),
            "--second" => second.push(Entry::parse(&value()?)?),
            "--seeds" => seeds = Some(value()?),
            "--take" => take = Some(count(value()?)?),
            "--frozen" => frozen = Some(value()?),
            "--gates" => gates = gate_pairs(&value()?)?,
            "--ticks" => ticks = Some(value()?.parse().map_err(|e| format!("--ticks: {e}"))?),
            "--jobs" => threads = count(value()?)?,
            "--out" => out = Some(value()?),
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let out = out.ok_or(format!("--out DIR is needed\n{USAGE}"))?;
    let list = SeedList::read(&seeds.ok_or(format!("--seeds FILE is needed\n{USAGE}"))?)?;
    list.admit(frozen.as_deref(), krobots_run::BUILD)?;
    let source = SeedSource {
        list: list.name.clone(),
        kind: list.kind.name(),
        of: list.seeds.len(),
        frozen,
    };
    let used: Vec<u64> = match take {
        Some(n) if n > list.seeds.len() => {
            return Err(format!("--take {n}: {} has {}", list.name, source.of))
        }
        Some(n) => list.seeds[..n].to_vec(),
        None => list.seeds,
    };
    let schedule = Schedule::new(&first, &second, gates, used, ticks)?;

    let io = |e: std::io::Error| format!("{out}: {e}");
    std::fs::create_dir_all(&out).map_err(io)?;
    let path = std::path::Path::new(&out).join("segments.jsonl");
    let mut file = std::io::BufWriter::new(std::fs::File::create(path).map_err(io)?);
    writeln!(file, "{}", header(&schedule, &source)).map_err(io)?;
    for e in entries(&schedule) {
        writeln!(file, "{}", entry_line(e)).map_err(io)?;
    }
    let total = schedule.jobs().len();
    eprintln!("{total} segments on {threads} threads");
    let start = std::time::Instant::now();
    let mut records = Vec::with_capacity(total);
    play(&schedule, threads, |r| {
        writeln!(file, "{}", r.json(&schedule)).map_err(io)?;
        records.push(r);
        if records.len() % 50 == 0 {
            eprintln!("{} of {total}, {:.0?}", records.len(), start.elapsed());
        }
        Ok(())
    })?;
    file.flush().map_err(io)?;
    eprintln!("wall time: {:.2?}", start.elapsed());

    // A first look; the full report is checkpoint 2's.
    for pair in records.chunks(2) {
        let [a, b] = pair else {
            unreachable!("every round has two segments")
        };
        let p = schedule.pairings[a.job.pairing].label();
        let (g, seed) = (a.job.gates, a.job.seed);
        match Round::of([a, b]) {
            Some(r) => println!(
                "{p}, gates {}-{}, seed {seed}: {} to {}, half points {:?}",
                g.0,
                g.1,
                show(&r.raw[0], 1),
                show(&r.raw[1], 1),
                r.half_points
            ),
            None => println!(
                "{p}, gates {}-{}, seed {seed}: no result (a failed run)",
                g.0, g.1
            ),
        }
    }
    Ok(())
}
