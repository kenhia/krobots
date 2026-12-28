//! Whole runs: what they write does not depend on how many threads played
//! them, a failed program leaves a gap and never a zero, and the ledger
//! knows what was played even when a run breaks.

use krobots_eval::json::Json;
use krobots_eval::ledger::{
    self, append, correct, read, write_totals, Attribution, Purpose, Totals,
};
use krobots_eval::markdown::summary;
use krobots_eval::output::SeedSource;
use krobots_eval::play::{play, play_job};
use krobots_eval::record::{FailureRecord, SegmentRecord};
use krobots_eval::report::Report;
use krobots_eval::run::{replay, run, Conduct, Import, FILES, PROGRESS, SUMS};
use krobots_eval::schedule::{Entry, Fixture, Job, Schedule, Team};
use krobots_eval::seeds::{Kind, SeedList};
use krobots_run::Status;
use krobots_sim::movement::MoveCommand;
use krobots_sim::orders::Order;
use krobots_sim::scoring::{ratio, whole, zero, Share};
use krobots_sim::segment::{
    Coach, CoachSetup, CoachView, Controller, Draws, TeamProgram, UnitSetup, View,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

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
        kind: Kind::Development,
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
        progress: PROGRESS,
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
    let (work, end) = play(&schedule, 4, PROGRESS, |_| {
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

fn wanderers(rosters: &[&str], seeds: Vec<u64>) -> Schedule {
    let first: Vec<Entry> = rosters
        .iter()
        .map(|r| entry(&format!("wanderer@{r}")))
        .collect();
    let second = [entry("wanderer@Balanced")];
    Schedule::new(&first, &second, vec![(1, 2)], seeds, Some(20)).unwrap()
}

/// While it is set, building this team waits.
static HOLD: AtomicBool = AtomicBool::new(false);
static SLOW: Fixture = Fixture {
    name: "slow",
    build: || {
        while HOLD.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(1));
        }
        Box::new(Faulty)
    },
};

/// The first two segments stall while the others finish: nothing can be
/// written, and the ledger still says what was played.
#[test]
fn a_stalled_first_segment_does_not_hold_up_the_account() {
    let schedule = Schedule::new(
        &[
            fixture(&SLOW, "wanderer@Balanced"),
            entry("wanderer@Balanced"),
            entry("wanderer@Armed wall"),
        ],
        &[entry("wanderer@Balanced")],
        vec![(1, 2)],
        vec![1],
        Some(20),
    )
    .unwrap();
    let dir = fresh("stalled");
    let how = Conduct {
        progress: Duration::from_millis(20),
        ..conduct(&dir, "out", 3)
    };
    HOLD.store(true, Ordering::Relaxed);
    let stalled = std::thread::scope(|scope| {
        let running = scope.spawn(|| run(&schedule, &source(1), &how));
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut seen = false;
        while !seen && Instant::now() < deadline && !running.is_finished() {
            std::thread::sleep(Duration::from_millis(5));
            let text = read(&how.ledger).unwrap_or_default();
            seen = text
                .lines()
                .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
                .any(|v| v["record"] == "progress" && v["completed"] == 4 && v["persisted"] == 0);
        }
        HOLD.store(false, Ordering::Relaxed);
        running.join().unwrap().unwrap();
        seen
    });
    assert!(stalled, "no progress line while the first segment stalled");
    let mut totals = Totals::default();
    totals.read("ledger", &read(&how.ledger).unwrap()).unwrap();
    assert_eq!((totals.all().completed, totals.all().unfinished), (6, 0));
}

/// The library, not only the command line, refuses seeds it may not play,
/// and leaves nothing behind.
#[test]
fn a_run_checks_its_seeds_itself() {
    let list = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../eval/seeds/heldout-100.txt"
    );
    let reserved = SeedList::read(list).unwrap().seeds[0];
    let mut schedule = wanderers(&["Balanced"], vec![1]);
    let dir = fresh("seeds");
    let refused = |schedule: &Schedule, kind, frozen: Option<&str>, purpose| {
        let seeds = SeedSource {
            kind,
            frozen: frozen.map(str::to_string),
            ..source(1)
        };
        let mut how = conduct(&dir, "out", 1);
        how.whose.purpose = purpose;
        let e = run(schedule, &seeds, &how).unwrap_err();
        let job = schedule.jobs()[0];
        assert_eq!(replay(schedule, &job, &seeds, &how).unwrap_err(), e);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "{e}");
        e
    };
    use Purpose::{Development, HeldOut, Reproduction};
    // Seeds of the wrong kind for the purpose, and a repeat of nothing.
    let e = refused(&schedule, Kind::Development, None, HeldOut);
    assert!(e.contains("cannot use development"), "{e}");
    let e = refused(&schedule, Kind::Development, None, Reproduction);
    assert!(e.contains("--parent"), "{e}");
    // Held-out seeds under a development name, then without a freeze, then
    // with one that is not this build. None of these is ever played.
    schedule.seeds = vec![1, reserved];
    let e = refused(&schedule, Kind::Development, None, Development);
    assert!(e.contains("reserved"), "{e}");
    let e = refused(&schedule, Kind::HeldOut, None, HeldOut);
    assert!(e.contains("--frozen"), "{e}");
    refused(&schedule, Kind::HeldOut, Some("000000000000"), HeldOut);
}

/// A schedule of permitted seeds is no pass for a job from elsewhere.
#[test]
fn a_replay_plays_only_a_segment_of_its_schedule() {
    let list = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../eval/seeds/heldout-100.txt"
    );
    let reserved = SeedList::read(list).unwrap().seeds[0];
    let schedule = wanderers(&["Balanced"], vec![1]);
    let dir = fresh("unscheduled");
    let how = conduct(&dir, "one.jsonl", 1);
    let job = schedule.jobs()[0];
    let strangers = [
        Job {
            seed: reserved,
            ..job
        },
        Job { seed: 2, ..job },
        Job {
            gates: (1, 3),
            ..job
        },
        Job { pairing: 1, ..job },
    ];
    for stranger in strangers {
        let e = replay(&schedule, &stranger, &source(1), &how).unwrap_err();
        assert!(e.contains("not a segment of this schedule"), "{e}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "{e}");
    }
}

#[test]
fn a_replay_is_entered_and_never_replaces_a_file() {
    let schedule = wanderers(&["Balanced"], vec![1]);
    let job = schedule.jobs()[1];
    let dir = fresh("replay");
    let how = conduct(&dir, "one.jsonl", 1);
    let (end, hash) = replay(&schedule, &job, &source(1), &how).unwrap();
    assert_eq!(hash, play_job(&schedule, &job).hash);
    assert_eq!((end.work.completed, end.work.ticks), (1, 20));
    let kept = std::fs::read(dir.join("one.jsonl")).unwrap();
    assert!(!kept.is_empty());
    let ledger = read(&how.ledger).unwrap();
    let mut totals = Totals::default();
    totals.read("ledger", &ledger).unwrap();
    assert_eq!((totals.all().runs, totals.all().completed), (1, 1));
    // The start says which segment it was.
    let start: serde_json::Value = serde_json::from_str(ledger.lines().next().unwrap()).unwrap();
    assert_eq!(start["scheduled"], 1);
    let of = &start["job"];
    assert_eq!((&of["pairing"], &of["seed"]), (&0.into(), &"1".into()));
    assert_eq!(
        (&of["gates"], &of["assignment"]),
        (&"1-2".into(), &"swapped".into())
    );
    // Again: refused before it plays, so there is nothing to enter.
    assert!(replay(&schedule, &job, &source(1), &how).is_err());
    assert_eq!(std::fs::read(dir.join("one.jsonl")).unwrap(), kept);
    assert_eq!(read(&how.ledger).unwrap(), ledger);
    // A new file that would be the new ledger.
    let both = Conduct {
        ledger: dir.join("new.jsonl"),
        ..conduct(&dir, "new.jsonl", 1)
    };
    let e = replay(&schedule, &job, &source(1), &both).unwrap_err();
    assert!(e.contains("that is the ledger"), "{e}");
    assert!(!dir.join("new.jsonl").exists());
}

#[test]
fn totals_replace_nothing_but_totals() {
    let dir = fresh("totals");
    let ledger = dir.join("ledger.jsonl");
    let batch = |name: &str| Import {
        batch: name.into(),
        whose: conduct(&dir, "", 1).whose,
        machine: "test".into(),
        logical: None,
        build: None,
        completed: 3,
        failed: 0,
        ticks: 60,
        workers: None,
        wall: None,
        busy: None,
    };
    batch("a").enter(&ledger).unwrap();
    // The same batch again, whatever else has changed.
    let again = Import {
        ticks: 61,
        ..batch("a")
    };
    let before = read(&ledger).unwrap();
    assert!(again
        .enter(&ledger)
        .unwrap_err()
        .contains("already entered"));
    assert_eq!(read(&ledger).unwrap(), before);
    batch("b").enter(&ledger).unwrap();

    // A ledger that calls itself Markdown, by its name, by another way of
    // writing its name, and by a second name for the same file.
    let disguised = dir.join("ledger.md");
    std::fs::copy(&ledger, &disguised).unwrap();
    let linked = dir.join("linked.md");
    std::fs::hard_link(&ledger, &linked).unwrap();
    let notes = dir.join("notes.md");
    std::fs::write(&notes, "# Run totals\n\nmine").unwrap();
    let roundabout = dir.join("..").join("totals").join("ledger.md");
    let ledgers = [ledger.clone(), disguised.clone()];
    for path in [&ledger, &disguised, &roundabout, &linked, &notes] {
        let before = std::fs::read(path).unwrap();
        let e = write_totals(&ledgers, path).unwrap_err();
        assert!(e.starts_with("--out"), "{e}");
        assert_eq!(std::fs::read(path).unwrap(), before, "{e}");
    }
    let absent = dir.join("segments.jsonl");
    assert!(write_totals(&ledgers[..1], &absent).is_err());
    assert!(!absent.exists());

    // A new file, and then the same one again.
    let out = dir.join("totals.md");
    write_totals(&ledgers[..1], &out).unwrap();
    let first = std::fs::read_to_string(&out).unwrap();
    assert!(
        first.contains("| test | faulty | development | 2 |"),
        "{first}"
    );
    batch("c").enter(&ledger).unwrap();
    write_totals(&ledgers[..1], &out).unwrap();
    let second = std::fs::read_to_string(&out).unwrap();
    assert!(second.contains("| test | faulty | development | 3 |"));
}

/// Settled under the lock: what would be skipped is never written.
#[test]
fn a_correction_that_breaks_a_rule_is_never_written() {
    let schedule = wanderers(&["Balanced"], vec![1]);
    let dir = fresh("corrections");
    let how = conduct(&dir, "out", 1);
    let id = run(&schedule, &source(1), &how).unwrap().run;
    let ledger = &how.ledger;
    let more = |e: &ledger::Entry| {
        Ok(Some(ledger::Entry {
            ticks: e.ticks + 1,
            ..e.clone()
        }))
    };
    let first = correct(ledger, &id, "test", "one more", more).unwrap();
    let before = read(ledger).unwrap();
    for (supersedes, by, reason) in [
        (id.as_str(), "test", "a branch"),
        ("nothing", "test", "unknown"),
        (&first, "", "nobody"),
        (&first, "test", " "),
    ] {
        assert!(correct(ledger, supersedes, by, reason, more).is_err());
    }
    let e = correct(ledger, &first, "test", "same", |e| Ok(Some(e.clone()))).unwrap_err();
    assert!(e.contains("changes nothing"), "{e}");
    assert_eq!(read(ledger).unwrap(), before);
    // The original lines are still there, and the last form is what counts.
    let second = correct(ledger, &first, "test", "and another", more).unwrap();
    assert_ne!(first, second);
    assert!(read(ledger).unwrap().starts_with(&before));
    let mut totals = Totals::default();
    totals.read("ledger", &read(ledger).unwrap()).unwrap();
    assert_eq!((totals.all().runs, totals.all().ticks), (1, 42));
    // Two at once: one of them finds the end of the chain has moved.
    let both = std::thread::scope(|scope| {
        let one = || correct(ledger, &second, "test", "a race", more).is_ok();
        let (a, b) = (scope.spawn(one), scope.spawn(one));
        [a.join().unwrap(), b.join().unwrap()]
    });
    assert_eq!(both.iter().filter(|ok| **ok).count(), 1);
    // A wrong path makes no ledger.
    let absent = dir.join("absent.jsonl");
    assert!(correct(&absent, &id, "test", "where", more).is_err());
    assert!(!absent.exists());
}

#[test]
fn writers_that_share_a_ledger_take_turns() {
    let ledger = fresh("turns").join("ledger.jsonl");
    // What a writer that died part way leaves.
    std::fs::write(&ledger, "{\"torn").unwrap();
    std::thread::scope(|scope| {
        for writer in 0..8u64 {
            let ledger = &ledger;
            scope.spawn(move || {
                for n in 0..25 {
                    let long = "x".repeat(20_000);
                    let line = [
                        ("writer", Json::Int(writer)),
                        ("n", Json::Int(n)),
                        ("x", Json::Text(long)),
                    ];
                    append(ledger, &Json::object(line)).unwrap();
                }
            });
        }
    });
    let text = read(&ledger).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("{\"torn"));
    let mut next = [0; 8];
    for l in lines {
        let v: serde_json::Value = serde_json::from_str(l).expect("a whole line");
        let writer = v["writer"].as_u64().unwrap() as usize;
        assert_eq!(v["n"], next[writer]);
        next[writer] += 1;
    }
    assert_eq!(next, [25; 8]);
}

/// Both sides field the same three variants, so labels alone cannot tell
/// one entrant's change from the other's.
#[test]
fn every_row_of_a_self_play_matrix_can_be_told_apart() {
    let hunters =
        ["autonomous", "opening-only", "full"].map(|v| entry(&format!("hunter:{v}@Balanced")));
    let s = Schedule::new(&hunters, &hunters, vec![(1, 2)], vec![7], Some(10)).unwrap();
    let records: Vec<_> = s.jobs().iter().map(|j| play_job(&s, j)).collect();
    let report = Report::new(&s, &records).unwrap();
    let shown = summary(&report, &source(1));
    let tables: Vec<&str> = shown.split("| Pairings |").skip(1).collect();
    assert_eq!(tables.len(), 2);
    for t in tables {
        let rows: Vec<Vec<&str>> = t
            .lines()
            .skip(2)
            .take_while(|l| l.starts_with('|'))
            .map(|l| l.split(" | ").take(5).collect())
            .collect();
        assert_eq!(rows.len(), 18, "{t}");
        let pairings: std::collections::BTreeSet<_> = rows.iter().map(|r| r[0]).collect();
        assert_eq!(pairings.len(), 18);
        // Without them, and without the entrant, rows do collide.
        let labels: std::collections::BTreeSet<_> =
            rows.iter().map(|r| (r[1], r[3], r[4])).collect();
        assert_eq!(labels.len(), 9);
        let changing: std::collections::BTreeSet<_> =
            rows.iter().map(|r| (r[1], r[2], r[3], r[4])).collect();
        assert_eq!(changing.len(), 18);
    }
}
