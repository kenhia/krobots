//! `krobots-eval`: plays a matrix of teams, reports what coaching added, and
//! keeps account of what it cost. See the crate's README, or `--help`.

// As in the library.
#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
#![forbid(unsafe_code)]

use krobots_eval::ledger::{total, write_totals, Attribution, Purpose};
use krobots_eval::output::SeedSource;
use krobots_eval::play::default_threads;
use krobots_eval::run::{replay, run, Conduct, Import, PROGRESS};
use krobots_eval::schedule::{Assignment, Entry, Schedule};
use krobots_eval::seeds::{admit, is_reserved, Kind, SeedList};
use krobots_run::BUILD;
use std::collections::BTreeMap;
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

krobots-eval records  play one segment of a matrix again and write all its records
  --first ENTRY --second ENTRY --seed N --gates A-B --assignment listed|swapped
  WHOSE --machine CLASS   normally --purpose reproduction --parent RUN
  [--ticks N] [--frozen COMMIT] [--ledger FILE] --out FILE

krobots-eval import   enter a batch of runs made with another tool in the ledger
  --batch NAME            the batch's own name; the same one is refused twice
  WHOSE --machine CLASS --completed N --ticks N [--failed N]
  --build COMMIT|unknown --processors N|unknown --workers N|unknown
  --wall-ms N|unknown --worker-ms N|unknown [--ledger FILE]

krobots-eval totals   add up the ledger, as markdown
  [--ledger FILE [...]] [--out FILE.md]   replaces only an earlier totals file

ENTRY is PROGRAM[:VARIANT]@ROSTER, e.g. hunter:opening-only@Balanced
VARIANT is autonomous, opening-only or full (the default)
WHOSE is --author NAME --team NAME --purpose PURPOSE --label TEXT [--parent RUN]
  --team is the team under development, or `shared` for a run that serves several
  --parent is the run this one repeats; a reproduction needs it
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
    "author",
    "team",
    "purpose",
    "label",
    "parent",
    "machine",
    "out",
    "ledger",
];
const IMPORT: &[&str] = &[
    "batch",
    "author",
    "team",
    "purpose",
    "label",
    "parent",
    "machine",
    "build",
    "processors",
    "completed",
    "failed",
    "ticks",
    "workers",
    "wall-ms",
    "worker-ms",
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

    /// A number that may be `unknown`, but not left out.
    fn known(&self, name: &str) -> Result<Option<u64>, String> {
        match self.one(name)? {
            "unknown" => Ok(None),
            _ => self.number(name),
        }
    }

    fn conduct(&self, threads: usize) -> Result<Conduct, String> {
        Ok(Conduct {
            whose: self.whose()?,
            machine: self.one("machine")?.to_string(),
            threads,
            out: self.maybe("out")?.map(PathBuf::from),
            ledger: self.ledger()?,
            progress: PROGRESS,
        })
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
    let how = args.conduct(args.above_zero("jobs")?.unwrap_or_else(default_threads))?;
    let list = SeedList::read(args.one("seeds")?)?;
    let frozen = args.maybe("frozen")?;
    // The whole list, whatever --take leaves of it; `run` checks what it plays.
    admit(list.kind, &list.seeds, frozen, BUILD)?;
    let source = SeedSource {
        list: list.name.clone(),
        kind: list.kind,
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
    let how = args.conduct(1)?;
    args.one("out")?;
    let seed = args.needed("seed")?;
    let source = SeedSource {
        list: "one seed".into(),
        kind: if is_reserved(seed) {
            Kind::HeldOut
        } else {
            Kind::Development
        },
        of: 1,
        frozen: args.maybe("frozen")?.map(str::to_string),
    };
    admit(source.kind, &[seed], source.frozen.as_deref(), BUILD)?;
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
    let (end, hash) = replay(&schedule, &job, &source, &how)?;
    println!("run: {}", end.run);
    println!("final state hash: 0x{hash:016x}");
    println!("records: {}", end.out.display());
    Ok(())
}

fn import(args: Args) -> Result<(), String> {
    let ms = |name: &str| Ok::<_, String>(args.known(name)?.map(Duration::from_millis));
    let id = Import {
        batch: args.one("batch")?.to_string(),
        whose: args.whose()?,
        machine: args.one("machine")?.to_string(),
        logical: args.known("processors")?,
        build: Some(args.one("build")?)
            .filter(|b| *b != "unknown")
            .map(str::to_string),
        completed: args.needed("completed")?,
        failed: args.number("failed")?.unwrap_or(0),
        ticks: args.needed("ticks")?,
        workers: args.known("workers")?,
        wall: ms("wall-ms")?,
        busy: ms("worker-ms")?,
    }
    .enter(&args.ledger()?)?;
    println!("run: {id}");
    Ok(())
}

fn totals(args: Args) -> Result<(), String> {
    let ledgers: Vec<PathBuf> = match args.all("ledger") {
        [] => vec![LEDGER.into()],
        given => given.iter().map(PathBuf::from).collect(),
    };
    match args.maybe("out")? {
        Some(out) => write_totals(&ledgers, Path::new(out)),
        None => {
            print!("{}", total(&ledgers)?.markdown());
            Ok(())
        }
    }
}
