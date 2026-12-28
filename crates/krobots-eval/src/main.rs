//! `krobots-eval`: plays a matrix of teams, reports what coaching added, and
//! keeps account of what it cost. See the crate's README, or `--help`.

// As in the library.
#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
#![forbid(unsafe_code)]

use krobots_eval::ledger::{Attribution, Purpose, Totals};
use krobots_eval::output::SeedSource;
use krobots_eval::play::default_threads;
use krobots_eval::run::{run, Conduct, Import};
use krobots_eval::schedule::{Assignment, Entry, Schedule};
use krobots_eval::seeds::{admit, is_reserved, Kind, SeedList};
use krobots_run::BUILD;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "krobots-eval run      play a matrix, report it and enter it in the ledger
  --first ENTRY [...] --second ENTRY [...]   every first team plays every second
  --seeds FILE [--take N] [--frozen COMMIT]  a seed list, or its first N
  WHOSE --machine CLASS                      for the ledger; CLASS is any label
  [--gates 1-2,1-3,2-3] [--ticks N]
  [--jobs N]      segments at once; default half the logical processors
  [--out DIR]     default a new directory in eval/out
  [--ledger FILE] default eval/ledger.jsonl

krobots-eval records  play one segment of a matrix and write all its records
  --first ENTRY --second ENTRY --seed N --gates A-B --assignment listed|swapped
  [--ticks N] [--frozen COMMIT] --out FILE

krobots-eval import   enter runs made with another tool in the ledger
  WHOSE --machine CLASS --completed N --ticks N --wall-seconds N
  [--failed N] [--build COMMIT] [--workers N --worker-seconds N] [--ledger FILE]

krobots-eval totals   add up the ledger, as markdown
  [--ledger FILE [...]] [--out FILE]

ENTRY is PROGRAM[:VARIANT]@ROSTER, e.g. hunter:opening-only@Balanced
VARIANT is autonomous, opening-only or full (the default)
WHOSE is --author NAME --team NAME --purpose PURPOSE --label TEXT [--parent RUN]
  --team is the team under development, or `shared` for a run that serves several
  PURPOSE is development, tuning, baseline, held-out or reproduction";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let done = match command.as_str() {
        "run" => Args::read(args, RUN).and_then(run_matrix),
        "records" => Args::read(args, RECORDS).and_then(records),
        "import" => Args::read(args, IMPORT).and_then(import),
        "totals" => Args::read(args, &["ledger", "out"]).and_then(totals),
        "--help" | "-h" | "help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("no command {other:?}\n{USAGE}")),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("krobots-eval: {e}");
            ExitCode::FAILURE
        }
    }
}

const RUN: &[&str] = &[
    "first", "second", "seeds", "take", "frozen", "author", "team", "purpose", "label", "parent",
    "machine", "gates", "ticks", "jobs", "out", "ledger",
];
const RECORDS: &[&str] = &[
    "first",
    "second",
    "seed",
    "gates",
    "assignment",
    "ticks",
    "frozen",
    "out",
];
const IMPORT: &[&str] = &[
    "author",
    "team",
    "purpose",
    "label",
    "parent",
    "machine",
    "completed",
    "failed",
    "ticks",
    "wall-seconds",
    "build",
    "workers",
    "worker-seconds",
    "ledger",
];

/// `--name value` arguments, each of a known name.
struct Args(BTreeMap<String, Vec<String>>);

impl Args {
    fn read(mut args: impl Iterator<Item = String>, known: &[&str]) -> Result<Self, String> {
        let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
        while let Some(a) = args.next() {
            if a == "--help" || a == "-h" {
                return Err(USAGE.to_string());
            }
            let name = a.strip_prefix("--").filter(|n| known.contains(n));
            let name = name.ok_or(format!("unknown argument {a}\n{USAGE}"))?;
            let value = args.next().ok_or(format!("{a} needs a value"))?;
            out.entry(name.to_string()).or_default().push(value);
        }
        Ok(Self(out))
    }

    fn all(&self, name: &str) -> &[String] {
        self.0.get(name).map_or(&[], Vec::as_slice)
    }

    fn maybe(&self, name: &str) -> Result<Option<&str>, String> {
        match self.all(name) {
            [] => Ok(None),
            [one] => Ok(Some(one)),
            _ => Err(format!("--{name} given twice")),
        }
    }

    fn one(&self, name: &str) -> Result<&str, String> {
        let value = self.maybe(name)?.filter(|v| !v.trim().is_empty());
        value.ok_or(format!("--{name} is needed (see --help)"))
    }

    fn number(&self, name: &str) -> Result<Option<u64>, String> {
        let read = |v: &str| {
            v.parse()
                .map_err(|_| format!("--{name} {v:?}: a whole number"))
        };
        self.maybe(name)?.map(read).transpose()
    }

    fn above_zero(&self, name: &str) -> Result<Option<usize>, String> {
        match self.number(name)? {
            Some(0) => Err(format!("--{name} 0: a whole number above zero")),
            n => Ok(n.map(|n| n as usize)),
        }
    }

    fn needed(&self, name: &str) -> Result<u64, String> {
        self.one(name)?;
        self.number(name).map(|n| n.unwrap_or_default())
    }

    fn ticks(&self) -> Result<Option<u32>, String> {
        let n = self.above_zero("ticks")?;
        n.map(|n| u32::try_from(n).map_err(|_| "--ticks: too many".to_string()))
            .transpose()
    }

    fn entries(&self, name: &str) -> Result<Vec<Entry>, String> {
        self.one_or_more(name)?
            .iter()
            .map(|e| Entry::parse(e))
            .collect()
    }

    fn one_or_more(&self, name: &str) -> Result<&[String], String> {
        match self.all(name) {
            [] => Err(format!("--{name} is needed (see --help)")),
            v => Ok(v),
        }
    }

    fn whose(&self) -> Result<Attribution, String> {
        Ok(Attribution {
            author: self.one("author")?.to_string(),
            team: self.one("team")?.to_string(),
            purpose: Purpose::named(self.one("purpose")?)?,
            label: self.one("label")?.to_string(),
            parent: self.maybe("parent")?.map(str::to_string),
        })
    }

    fn ledger(&self) -> Result<PathBuf, String> {
        Ok(self.maybe("ledger")?.unwrap_or(LEDGER).into())
    }
}

const LEDGER: &str = "eval/ledger.jsonl";

fn gate_pairs(s: &str) -> Result<Vec<(u32, u32)>, String> {
    s.split(',')
        .map(|p| {
            let (a, b) = p.split_once('-')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect::<Option<_>>()
        .ok_or(format!("--gates {s:?}: give pairs such as 1-2,1-3"))
}

fn run_matrix(args: Args) -> Result<(), String> {
    let how = Conduct {
        whose: args.whose()?,
        machine: args.one("machine")?.to_string(),
        threads: args.above_zero("jobs")?.unwrap_or_else(default_threads),
        out: args.maybe("out")?.map(PathBuf::from),
        ledger: args.ledger()?,
    };
    let list = SeedList::read(args.one("seeds")?)?;
    let frozen = args.maybe("frozen")?;
    admit(list.kind, &list.seeds, frozen, BUILD)?;
    let source = SeedSource {
        list: list.name.clone(),
        kind: list.kind.name(),
        of: list.seeds.len(),
        frozen: frozen.map(str::to_string),
    };
    let take = args.above_zero("take")?.unwrap_or(source.of);
    let seeds = list
        .seeds
        .get(..take)
        .ok_or(format!("--take {take}: {} has {}", list.name, source.of))?;
    let schedule = Schedule::new(
        &args.entries("first")?,
        &args.entries("second")?,
        gate_pairs(args.maybe("gates")?.unwrap_or("1-2,1-3,2-3"))?,
        seeds.to_vec(),
        args.ticks()?,
    )?;
    eprintln!(
        "{} segments, {} at once",
        schedule.jobs().len(),
        how.threads
    );
    let end = run(&schedule, &source, &how)?;
    println!("run: {}", end.run);
    println!("output: {}", end.out.display());
    println!("output digest: {}", end.digest);
    println!(
        "played: {} completed, {} failed, {} ticks, {} workers, {:.1?}",
        end.work.completed, end.work.failed, end.work.ticks, end.work.workers, end.wall
    );
    Ok(())
}

fn records(args: Args) -> Result<(), String> {
    let seed = args.needed("seed")?;
    let kind = if is_reserved(seed) {
        Kind::HeldOut
    } else {
        Kind::Development
    };
    admit(kind, &[seed], args.maybe("frozen")?, BUILD)?;
    let name = args.one("assignment")?;
    let assignment = Assignment::BOTH
        .into_iter()
        .find(|a| a.name() == name)
        .ok_or(format!("--assignment {name:?}: listed or swapped"))?;
    let schedule = Schedule::new(
        &[Entry::parse(args.one("first")?)?],
        &[Entry::parse(args.one("second")?)?],
        gate_pairs(args.one("gates")?)?,
        vec![seed],
        args.ticks()?,
    )?;
    if schedule.gates.len() != 1 {
        return Err("--gates: one pair".into());
    }
    let job = schedule
        .jobs()
        .into_iter()
        .find(|j| j.assignment == assignment)
        .expect("a schedule plays both assignments");
    let mut segment = schedule.set_up(&job)?;
    segment.run_to_end();
    let out = args.one("out")?;
    let io = |e: std::io::Error| format!("{out}: {e}");
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out)
        .map_err(io)?
        .write_all(krobots_run::records::records(&segment).as_bytes())
        .map_err(io)?;
    println!("final state hash: 0x{:016x}", segment.state_hash());
    println!("records: {out}");
    Ok(())
}

fn import(args: Args) -> Result<(), String> {
    let wall = Duration::from_secs(args.needed("wall-seconds")?);
    let workers = args.above_zero("workers")?.unwrap_or(1) as u64;
    let busy = match args.number("worker-seconds")? {
        Some(s) => Duration::from_secs(s),
        None if workers == 1 => wall,
        None => return Err("--workers above 1 needs --worker-seconds".into()),
    };
    let id = Import {
        whose: args.whose()?,
        machine: args.one("machine")?.to_string(),
        build: args.maybe("build")?.map(str::to_string),
        completed: args.needed("completed")?,
        failed: args.number("failed")?.unwrap_or(0),
        ticks: args.needed("ticks")?,
        wall,
        workers,
        busy,
    }
    .enter(&args.ledger()?)?;
    println!("run: {id}");
    Ok(())
}

fn totals(args: Args) -> Result<(), String> {
    let default = [LEDGER.to_string()];
    let ledgers = match args.all("ledger") {
        [] => &default[..],
        given => given,
    };
    let mut totals = Totals::default();
    for l in ledgers {
        let text = std::fs::read_to_string(l).map_err(|e| format!("{l}: {e}"))?;
        totals.read(l, &text)?;
    }
    let shown = totals.markdown();
    match args.maybe("out")? {
        // Made afresh from the ledger each time, so replacing it is the point.
        Some(out) => std::fs::write(Path::new(out), shown).map_err(|e| format!("{out}: {e}")),
        None => {
            print!("{shown}");
            Ok(())
        }
    }
}
