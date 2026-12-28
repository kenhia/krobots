//! Whole runs: what they write does not depend on how many threads played
//! them, a failed program leaves a gap and never a zero, and the ledger
//! knows what was played even when a run breaks.

use krobots_eval::ledger::{Attribution, Purpose, Totals};
use krobots_eval::output::SeedSource;
use krobots_eval::play::{play, play_job};
use krobots_eval::record::{FailureRecord, SegmentRecord};
use krobots_eval::report::Report;
use krobots_eval::run::{run, Conduct, FILES, SUMS};
use krobots_eval::schedule::{Entry, Fixture, Schedule, Team};
use krobots_run::Status;
use krobots_sim::movement::MoveCommand;
use krobots_sim::orders::Order;
use krobots_sim::scoring::{ratio, whole, zero, Share};
use krobots_sim::segment::{
    Coach, CoachSetup, CoachView, Controller, Draws, TeamProgram, UnitSetup, View,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct Still;

impl Controller for Still {
    fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
        MoveCommand::default()
    }
}

/// Its coach breaks on tick 40 in about half of all segments.
struct Faulty;

struct FaultyCoach(bool);

impl Coach for FaultyCoach {
    fn orders(&mut self, view: &CoachView, _: &mut [Option<Order>], draws: &mut dyn Draws) {
        if view.tick == 0 {
            self.0 = draws.next_u64() % 2 == 1;
        }
        assert!(!(self.0 && view.tick == 40), "lost the | thread");
    }

    fn replay_state(&self) -> Vec<u64> {
        vec![self.0.into()]
    }
}

impl TeamProgram for Faulty {
    fn name(&self) -> &str {
        "faulty"
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(Still)
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(FaultyCoach(false)))
    }
}

static FAULTY: Fixture = Fixture {
    name: "faulty",
    build: || Box::new(Faulty),
};

fn entry(s: &str) -> Entry {
    Entry::parse(s).unwrap()
}

/// `like`'s variant and hardware with a fixture's program.
fn fixture(program: &'static Fixture, like: &str) -> Entry {
    Entry {
        program: Team::Fixture(program),
        ..entry(like)
    }
}

fn source(of: usize) -> SeedSource {
    SeedSource {
        list: "test".into(),
        kind: "development",
        of,
        frozen: None,
    }
}

/// An empty directory of this test's own.
fn fresh(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn conduct(dir: &std::path::Path, out: &str, threads: usize) -> Conduct {
    Conduct {
        whose: Attribution {
            author: "test".into(),
            team: "faulty".into(),
            purpose: Purpose::Development,
            label: "threads".into(),
            parent: None,
        },
        machine: "test".into(),
        threads,
        out: Some(dir.join(out)),
        ledger: dir.join("ledger.jsonl"),
    }
}

#[test]
fn every_thread_count_writes_the_same_output() {
    // Teams of very different cost, so that segments finish out of order,
    // and one that fails some of its runs.
    let schedule = Schedule::new(
        &[
            fixture(&FAULTY, "hunter@Balanced"),
            fixture(&FAULTY, "hunter:opening-only@Balanced"),
            entry("hunter@Balanced"),
            entry("wanderer@Armed wall"),
        ],
        &[entry("hunter:opening-only@Scout net")],
        vec![(1, 2), (2, 3)],
        vec![1, 2, 3, 4],
        Some(100),
    )
    .unwrap();
    let dir = fresh("threads");
    let read = |out: &str, name: &str| std::fs::read(dir.join(out).join(name)).unwrap();
    let mut digests = Vec::new();
    for threads in [1, 2, 5, 64] {
        let out = threads.to_string();
        let end = run(&schedule, &source(4), &conduct(&dir, &out, threads)).unwrap();
        // One segment each for the most threads, so all of them do start.
        assert_eq!(end.work.workers, threads);
        assert_eq!((end.work.started, end.work.interrupted()), (64, 0));
        assert!(
            end.work.failed > 0 && end.work.failed < 16,
            "{:?}",
            end.work
        );
        for name in FILES.iter().chain([&SUMS]) {
            assert!(read(&out, name) == read("1", name), "{name}, {threads}");
        }
        digests.push(end.digest);
    }
    assert!(digests.iter().all(|d| *d == digests[0]));

    let lines = |name: &str| -> Vec<serde_json::Value> {
        String::from_utf8(read("1", name))
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).expect("a JSON object"))
            .collect()
    };
    let segments = lines(FILES[0]);
    let of = |r: &str| segments.iter().filter(|v| v["record"] == r).count();
    assert_eq!((of("header"), of("entry"), of("segment")), (1, 5, 64));
    // The failures are in the summary, named, and out of the figures.
    let summary = lines(FILES[1]);
    let c = summary
        .iter()
        .find(|v| v["record"] == "comparison")
        .unwrap();
    let pooled = &c["figures"][2];
    let seeds = pooled["round_margin_difference"]["seeds"].as_u64().unwrap();
    assert!(seeds < 4);
    let why = pooled["excluded"][0]["why"].as_str().unwrap();
    assert!(
        why.contains("faulty at gate") && why.contains("tick 40"),
        "{why}"
    );
    let shown = String::from_utf8(read("1", FILES[2])).unwrap();
    assert!(shown.contains("lost the \\| thread"), "{shown}");

    // Four runs in the ledger, every segment accounted for.
    let mut totals = Totals::default();
    let ledger = std::fs::read_to_string(dir.join("ledger.jsonl")).unwrap();
    totals.read("ledger", &ledger).unwrap();
    let all = totals.all();
    assert_eq!((all.runs, all.errors, all.unfinished), (4, 0, 0));
    assert_eq!(all.completed + all.failed, 4 * 64);

    // Existing output is never written over, and a refusal is not a run.
    let again = run(&schedule, &source(4), &conduct(&dir, "1", 1)).unwrap_err();
    assert!(again.contains("already there"), "{again}");
    assert_eq!(
        std::fs::read_to_string(dir.join("ledger.jsonl")).unwrap(),
        ledger
    );
}

#[test]
fn a_failed_write_stops_the_run() {
    let schedule = Schedule::new(
        &[entry("wanderer@Balanced")],
        &[entry("wanderer@Balanced")],
        vec![(1, 2)],
        (0..50).collect(),
        Some(50),
    )
    .unwrap();
    let mut taken = 0;
    let (work, end) = play(&schedule, 4, |_, _| {
        taken += 1;
        if taken == 3 {
            Err("disk full".into())
        } else {
            Ok(())
        }
    });
    assert_eq!((end, taken), (Err("disk full".to_string()), 3));
    // More may have been played than was handed on, and it is all counted.
    assert!(work.completed >= 3 && work.started < 100, "{work:?}");
    assert_eq!(work.interrupted(), 0);
}

/// Breaks the harness itself, not a program's run: building the program is
/// not a guarded call.
static BUILDS_LEFT: AtomicU32 = AtomicU32::new(u32::MAX);
static UNBUILDABLE: Fixture = Fixture {
    name: "unbuildable",
    build: || {
        let left = BUILDS_LEFT.load(Ordering::Relaxed);
        assert!(left > 0, "no more of these");
        BUILDS_LEFT.store(left - 1, Ordering::Relaxed);
        Box::new(Faulty)
    },
};

#[test]
fn a_broken_run_is_in_the_ledger_with_what_it_did() {
    let schedule = Schedule::new(
        &[fixture(&UNBUILDABLE, "wanderer@Balanced")],
        &[entry("wanderer@Balanced")],
        vec![(1, 2)],
        vec![1, 2, 3],
        Some(30),
    )
    .unwrap();
    BUILDS_LEFT.store(2, Ordering::Relaxed);
    let dir = fresh("broken");
    let e = run(&schedule, &source(3), &conduct(&dir, "out", 1)).unwrap_err();
    assert!(e.contains("panicked playing"), "{e}");
    let ledger = std::fs::read_to_string(dir.join("ledger.jsonl")).unwrap();
    let lines: Vec<serde_json::Value> = ledger
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let [start, end] = &lines[..] else {
        panic!("{ledger}")
    };
    assert_eq!(
        (&start["record"], &start["scheduled"]),
        (&"start".into(), &6.into())
    );
    assert_eq!(start["run"], end["run"]);
    assert_eq!(end["status"], "error");
    for (k, n) in [
        ("started", 3),
        ("completed", 2),
        ("failed", 0),
        ("interrupted", 1),
        ("persisted", 2),
        ("ticks", 60),
    ] {
        assert_eq!(end[k], n, "{k}");
    }
    // What was played is on disk; no summary pretends the run was whole.
    let kept = std::fs::read_to_string(dir.join("out").join(FILES[0])).unwrap();
    assert_eq!(kept.matches("\"record\":\"segment\"").count(), 2);
    assert!(!dir.join("out").join(FILES[1]).exists());
}

/// Full and opening only against Wanderer on two gate pairs and two seeds,
/// ten ticks long and so scoreless until a test says otherwise.
fn small() -> (Schedule, Vec<SegmentRecord>) {
    let s = Schedule::new(
        &[
            entry("hunter@Balanced"),
            entry("hunter:opening-only@Balanced"),
        ],
        &[entry("wanderer@Balanced")],
        vec![(1, 2), (1, 3)],
        vec![7, 8],
        Some(10),
    )
    .unwrap();
    let records = s.jobs().iter().map(|j| play_job(&s, j)).collect();
    (s, records)
}

#[test]
fn a_seed_is_one_observation_however_many_gate_pairs_it_played() {
    let (s, mut records) = small();
    let c = s.comparisons()[0];
    let at = |pairing: usize, gate_pair: usize, seed: usize, assignment: usize| {
        8 * pairing + 4 * gate_pair + 2 * seed + assignment
    };
    let mut give = |k: usize, credit: i64| {
        let score = &mut records[k].teams[0].score.as_mut().unwrap().0;
        score.hostile.insert(Share::Hit, whole(credit));
    };
    // Differences in round margin: +30 and 0 on the first gate pair, -10 and
    // +4 on the second.
    give(at(c.more, 0, 0, 0), 10);
    give(at(c.more, 0, 0, 1), 20);
    give(at(c.less, 1, 0, 1), 10);
    give(at(c.more, 1, 1, 0), 4);
    let report = Report::new(&s, &records).unwrap();
    assert_eq!(report.openings_checked, 8);

    let first = report.compare(&c, &[0]);
    assert_eq!((first.margin.n, first.margin.mean), (2, Some(whole(15))));
    assert_eq!(first.by_assignment[1].mean, Some(whole(10)));
    // Pooled: 10 and 2, so two observations and not four.
    let pooled = report.compare(&c, &[0, 1]);
    assert_eq!((pooled.margin.n, &pooled.margin.mean), (2, &Some(whole(6))));
    let half = 12.706204736174705 * 4.0;
    assert_eq!(pooled.margin.interval, Some([6.0 - half, 6.0 + half]));
    // Points are given a round at a time, then averaged: 1 and -1, 0 and 1.
    // Pooling the raw scores first would have given seed 8 a whole point.
    assert_eq!(pooled.points.mean, Some(ratio(1, 4)));
    assert_eq!((pooled.points.above, pooled.points.equal), (1, 1));

    let full = report.describe(c.more, &[0, 1]);
    assert_eq!((full.rounds, full.scoreless), ([4, 4, 0, 0], 2));
    assert_eq!(full.sides[0].record, [2, 2, 0]);
    assert_eq!(full.sides[1].record, [0, 2, 2]);
    // Two wins; the scoreless draws earn nothing.
    assert_eq!(full.sides[0].points, whole(2));
    assert_eq!(full.sides[1].points, zero());
}

#[test]
fn a_missing_result_is_left_out_and_never_a_zero() {
    let (s, mut records) = small();
    let c = s.comparisons()[0];
    // The less coached team fails once, on the second gate pair and seed.
    let failed = &mut records[8 * c.less + 4 + 2];
    failed.status = Status::Failed;
    failed.failure = Some(FailureRecord {
        gate: 1,
        program: Some("hunter:opening-only".into()),
        operation: "Coach".into(),
        roster_index: None,
        tick: 3,
        league: false,
        message: "lost".into(),
    });
    failed.teams.iter_mut().for_each(|t| t.score = None);
    let report = Report::new(&s, &records).unwrap();
    assert_eq!(report.compare(&c, &[0]).margin.n, 2);
    for scope in [vec![1], vec![0, 1]] {
        let x = report.compare(&c, &scope);
        assert_eq!((x.margin.n, x.points.n), (1, 1));
        assert_eq!(x.margin.interval, None);
        assert_eq!(x.missing.len(), 1);
        assert_eq!((x.missing[0].seed, x.missing[0].gates), (8, (1, 3)));
    }
    let d = report.describe(c.less, &[0, 1]);
    assert_eq!(d.segments, [8, 7, 1]);
    // Seed 8's other round is complete, but no pooled figure can use it.
    assert_eq!(d.rounds, [4, 3, 1, 1]);
    assert_eq!(report.describe(c.more, &[0, 1]).rounds, [4, 4, 0, 0]);
}

#[test]
fn an_opening_that_differs_is_an_experiment_error() {
    let (s, records) = small();
    let c = s.comparisons()[0];
    let changes: [fn(&mut SegmentRecord); 4] = [
        |r| r.teams[0].coaching.opening_draws[0].push(' '),
        |r| drop(r.teams[0].coaching.opening_orders.pop()),
        |r| r.teams[0].coaching.refused_later = 1,
        |r| r.segment_seed ^= 1,
    ];
    for change in changes {
        let mut changed = records.clone();
        change(&mut changed[8 * c.less + 5]);
        let e = Report::new(&s, &changed).err().expect("refused");
        assert!(e.contains("experiment error"), "{e}");
    }
    assert!(Report::new(&s, &records[2..]).is_err());
}
