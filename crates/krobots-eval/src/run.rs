//! One run from start to finish: the output files, the ledger's lines, and
//! what happens when something goes wrong in between.

use crate::json::Json;
use crate::ledger::{
    accepted, append, append_with, now, utc, work_fields, Attribution, Entry, Purpose,
};
use crate::markdown::summary;
use crate::output::{entries, entry_line, header, schedule_id, sha256, SeedSource};
use crate::play::{logical_processors, play, Step, Work};
use crate::record::{gates, SegmentRecord};
use crate::report::Report;
use crate::schedule::{Job, Schedule, HOLD_FIRE};
use crate::seeds::{admit, Kind};
use crate::variant::VARIANTS_VERSION;
use krobots_run::BUILD;
use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::random::RANDOM_SERVICE_VERSION;
use krobots_sim::unit::Rules;
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// The segments, the summary for machines, the summary for people.
pub const FILES: [&str; 3] = ["segments.jsonl", "summary.jsonl", "summary.md"];
/// Their digests, as `sha256sum` writes and checks them. This file's own
/// digest stands for the whole output.
pub const SUMS: &str = "SHA256SUMS";

/// How often a run notes its progress in the ledger. What a killed run did
/// after its last note is lost to the accounts.
pub const PROGRESS: Duration = Duration::from_secs(30);

/// Everything about a run that its output does not depend on.
#[derive(Clone, Debug)]
pub struct Conduct {
    /// Whose it is and what for.
    pub whose: Attribution,
    /// The machine's class: a label, not a name or an address.
    pub machine: String,
    /// Segments to play at once.
    pub threads: usize,
    /// Where the output goes; by default a new directory in `eval/out`
    /// named for the run.
    pub out: Option<PathBuf>,
    /// The ledger.
    pub ledger: PathBuf,
    /// How often to note progress in it; [`PROGRESS`] but for tests.
    pub progress: Duration,
}

/// How a run ended.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// Its identity in the ledger.
    pub run: String,
    /// Where its output is.
    pub out: PathBuf,
    /// What was played.
    pub work: Work,
    /// How long it took.
    pub wall: Duration,
    /// The digest of its [`SUMS`].
    pub digest: String,
}

/// Whether this build may play these seeds for this purpose. Every way of
/// playing a schedule asks this before it creates or plays anything.
fn check(schedule: &Schedule, seeds: &SeedSource, whose: &Attribution) -> Result<(), String> {
    admit(seeds.kind, &schedule.seeds, seeds.frozen.as_deref(), BUILD)?;
    match whose.purpose {
        Purpose::Reproduction if whose.parent.is_none() => {
            Err("a reproduction names the run it repeats (--parent)".into())
        }
        Purpose::Reproduction => Ok(()),
        p if (p == Purpose::HeldOut) == (seeds.kind == Kind::HeldOut) => Ok(()),
        p => Err(format!(
            "a {} run cannot use {} seeds",
            p.name(),
            seeds.kind.name()
        )),
    }
}

/// A new run's identity.
fn identity(schedule: &Schedule) -> String {
    let time = utc(now()).replace(['-', ':'], "");
    // Two runs begun in one second by two processes differ in the last
    // part; by one process, in the count.
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let which = &schedule_id(schedule)[..8];
    format!("{time}-{which}-{}-{n}", std::process::id())
}

/// Opens a file that must not be there yet.
fn create(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Plays `schedule` and writes its output, entering the run in the ledger
/// before the first segment and after the last, whatever happens between.
/// Refuses seeds this build may not play, and output that is already there.
pub fn run(schedule: &Schedule, seeds: &SeedSource, how: &Conduct) -> Result<Outcome, String> {
    check(schedule, seeds, &how.whose)?;
    let id = identity(schedule);
    let out = how
        .out
        .clone()
        .unwrap_or_else(|| Path::new("eval/out").join(&id));
    for name in FILES.iter().chain([&SUMS]) {
        if out.join(name).exists() {
            return Err(format!(
                "{} is already there: give a new --out",
                out.join(name).display()
            ));
        }
    }
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let start = start_line(&id, None, schedule, seeds, how, &out);
    append(&how.ledger, &start)?;
    let mut progress = Progress::new();
    let end = carry_out(schedule, seeds, how, &id, &out, &mut progress);
    finish(id, out, how, progress, end)
}

/// Plays one of `schedule`'s segments and writes its complete records to the
/// new file `out`, entered in the ledger like any other run. Returns the
/// final state hash too, to compare with the segment's line.
pub fn replay(
    schedule: &Schedule,
    job: &Job,
    seeds: &SeedSource,
    how: &Conduct,
) -> Result<(Outcome, u64), String> {
    check(schedule, seeds, &how.whose)?;
    // The check above is of the schedule's seeds, so it says nothing of a job
    // from anywhere else.
    if !schedule.jobs().contains(job) {
        return Err(format!("not a segment of this schedule: {job:?}"));
    }
    let out = how.out.clone().ok_or("--out FILE is needed")?;
    let mut file = create(&out)?;
    // The new file can only be the ledger if there was no ledger yet.
    let real = |p: &Path| p.canonicalize().ok();
    if real(&out) == real(&how.ledger) {
        drop(file);
        let _ = std::fs::remove_file(&out);
        return Err(format!("--out {}: that is the ledger", out.display()));
    }
    let id = identity(schedule);
    let start = start_line(&id, Some(job), schedule, seeds, how, &out);
    append(&how.ledger, &start)?;
    let mut progress = Progress::new();
    progress.work.workers = 1;
    progress.work.started = 1;
    let mut hash = 0;
    let end = (|| {
        let played = catch_unwind(AssertUnwindSafe(|| {
            let mut segment = schedule.set_up(job)?;
            segment.run_to_end();
            Ok::<_, String>(segment)
        }));
        let took = progress.clock.elapsed();
        progress.work.busy = took;
        let segment = played.map_err(|_| format!("the simulator panicked playing {job:?}"))??;
        progress.work.busy = Duration::ZERO;
        progress
            .work
            .add(&SegmentRecord::of(schedule, job, &segment), took);
        hash = segment.state_hash();
        let text = krobots_run::records::records(&segment);
        file.write_all(text.as_bytes())
            .map_err(|e| format!("{}: {e}", out.display()))?;
        progress.persisted = 1;
        Ok(sha256(text.as_bytes()))
    })();
    finish(id, out, how, progress, end).map(|o| (o, hash))
}

/// Enters the end of a run, however it ended.
fn finish(
    id: String,
    out: PathBuf,
    how: &Conduct,
    progress: Progress,
    end: Result<String, String>,
) -> Result<Outcome, String> {
    let wall = progress.clock.elapsed();
    let work = progress.work;
    let (status, error) = match &end {
        Err(e) => ("error", Some(e.clone())),
        Ok(_) if work.failed > 0 => ("complete-with-failed-segments", None),
        Ok(_) => ("complete", None),
    };
    let mut line = vec![
        ("record", Json::text("end")),
        ("run", Json::text(&id)),
        ("utc", Json::text(utc(now()))),
        ("status", Json::text(status)),
        ("error", Json::option(error, Json::Text)),
        ("output_digest", Json::option(end.as_ref().ok(), Json::text)),
    ];
    line.extend(work_fields(&work, progress.persisted, wall));
    let entered = append(&how.ledger, &Json::object(line));
    let digest = end.map_err(|e| format!("run {id}: {e}"))?;
    entered?;
    Ok(Outcome {
        run: id,
        out,
        work,
        wall,
        digest,
    })
}

/// `job` is the one segment a replay plays; a whole run has none.
fn start_line(
    id: &str,
    job: Option<&Job>,
    schedule: &Schedule,
    seeds: &SeedSource,
    how: &Conduct,
    out: &Path,
) -> Json {
    let state = match BUILD {
        "unknown" => "unknown",
        b if b.ends_with("-dirty") => "dirty",
        _ => "clean",
    };
    let named = Rules::ref9().params.segment_ticks;
    let program = |(label, (name, version)): (&String, &(String, String))| {
        Json::object([
            ("entry", Json::text(label)),
            ("program", Json::text(name)),
            ("version", Json::text(version)),
        ])
    };
    let scheduled = job.map_or(schedule.jobs().len(), |_| 1);
    let mut line = vec![
        ("record", Json::text("start")),
        ("run", Json::text(id)),
        ("utc", Json::text(utc(now()))),
        (
            "command",
            Json::text(if job.is_some() { "records" } else { "run" }),
        ),
        (
            "job",
            Json::option(job, |j| {
                Json::object([
                    ("pairing", Json::Int(j.pairing as u64)),
                    ("teams", Json::text(schedule.pairings[j.pairing].label())),
                    ("gates", gates(j.gates)),
                    ("seed", Json::text(j.seed.to_string())),
                    ("assignment", Json::text(j.assignment.name())),
                ])
            }),
        ),
    ];
    line.extend(how.whose.fields());
    line.extend([
        ("build", Json::text(BUILD)),
        ("build_state", Json::text(state)),
        (
            "programs",
            Json::List(schedule.programs.iter().map(program).collect()),
        ),
        ("hold_fire", Json::Bool(HOLD_FIRE)),
        ("variants", Json::text(VARIANTS_VERSION)),
        ("rules", Json::text(RULES_VERSION)),
        ("configuration", Json::text(CONFIG_VERSION)),
        ("scout_controller", Json::text(SCOUT_CONTROLLER_VERSION)),
        ("maths", Json::text(MATHS_VERSION)),
        ("random_service", Json::text(RANDOM_SERVICE_VERSION)),
        ("seed_list", Json::text(&seeds.list)),
        ("seed_kind", Json::text(seeds.kind.name())),
        ("frozen", Json::option(seeds.frozen.clone(), Json::Text)),
        (
            "seeds",
            Json::List(
                schedule
                    .seeds
                    .iter()
                    .map(|s| Json::text(s.to_string()))
                    .collect(),
            ),
        ),
        (
            "gate_pairs",
            Json::List(schedule.gates.iter().map(|g| gates(*g)).collect()),
        ),
        ("schedule", Json::text(schedule_id(schedule))),
        (
            "tick_limit",
            Json::Int(schedule.ticks.unwrap_or(named).into()),
        ),
        ("scheduled", Json::Int(scheduled as u64)),
        (
            "profile",
            Json::text(if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }),
        ),
        ("machine", Json::text(&how.machine)),
        ("logical_processors", Json::Int(logical_processors() as u64)),
        ("workers_requested", Json::Int(how.threads as u64)),
        ("output", Json::text(out.display().to_string())),
    ]);
    Json::object(line)
}

/// How far a run has got.
struct Progress {
    clock: Instant,
    work: Work,
    persisted: u64,
}

impl Progress {
    fn new() -> Self {
        Self {
            clock: Instant::now(),
            work: Work::default(),
            persisted: 0,
        }
    }
}

/// Plays, writes and reports. `progress` says how far it got even if it
/// fails.
fn carry_out(
    schedule: &Schedule,
    seeds: &SeedSource,
    how: &Conduct,
    id: &str,
    out: &Path,
    progress: &mut Progress,
) -> Result<String, String> {
    let mut file = create(&out.join(FILES[0]))?;
    let mut text = String::new();
    // One write a line, unbuffered: what is counted as persisted is.
    let mut write = |line: Json| {
        let line = format!("{line}\n");
        let done = file.write_all(line.as_bytes());
        done.map_err(|e| format!("{}: {e}", FILES[0]))?;
        text.push_str(&line);
        Ok::<_, String>(())
    };
    write(header(schedule, seeds))?;
    for e in entries(schedule) {
        write(entry_line(e))?;
    }
    let total = schedule.jobs().len();
    let mut records: Vec<SegmentRecord> = Vec::with_capacity(total);
    let (played, end) = play(schedule, how.threads, how.progress, |step| {
        match step {
            Step::Segment(r) => {
                write(r.json(schedule))?;
                records.push(*r);
                progress.persisted += 1;
            }
            Step::Tick(work) => {
                let wall = progress.clock.elapsed();
                let done = work.completed + work.failed;
                eprintln!("{done} of {total} segments, {wall:.0?}");
                let mut line = vec![
                    ("record", Json::text("progress")),
                    ("run", Json::text(id)),
                    ("utc", Json::text(utc(now()))),
                ];
                line.extend(work_fields(work, progress.persisted, wall));
                append(&how.ledger, &Json::object(line))?;
            }
        }
        Ok(())
    });
    progress.work = played;
    end?;
    let report = Report::new(schedule, &records)?;
    let texts = [text, report.json_lines(seeds), summary(&report, seeds)];
    let mut sums = String::new();
    for (name, text) in FILES.iter().zip(&texts) {
        if *name != FILES[0] {
            let done = create(&out.join(name))?.write_all(text.as_bytes());
            done.map_err(|e| format!("{name}: {e}"))?;
        }
        sums.push_str(&format!("{}  {name}\n", sha256(text.as_bytes())));
    }
    let done = create(&out.join(SUMS))?.write_all(sums.as_bytes());
    done.map_err(|e| format!("{SUMS}: {e}"))?;
    Ok(sha256(sums.as_bytes()))
}

/// A batch of runs made without the harness, entered by hand. `None` is
/// what nobody knows.
#[derive(Clone, Debug)]
pub struct Import {
    /// The batch's own name, chosen once: where its results are, or the
    /// commit and time it was run. Entering it again is refused. Runs played
    /// again are another batch.
    pub batch: String,
    /// Whose they are and what for.
    pub whose: Attribution,
    /// The machine's class.
    pub machine: String,
    /// Its logical processors.
    pub logical: Option<u64>,
    /// The build that played them.
    pub build: Option<String>,
    /// Segments played to an official end.
    pub completed: u64,
    /// Failed segments.
    pub failed: u64,
    /// Ticks played.
    pub ticks: u64,
    /// Segments played at once, if it was the same number throughout.
    pub workers: Option<u64>,
    /// Wall time.
    pub wall: Option<Duration>,
    /// The time the workers spent together.
    pub busy: Option<Duration>,
}

impl Import {
    /// Enters it, unless `ledger` has the batch already ([`Totals::read`]
    /// refuses it in two ledgers). Returns its identity.
    ///
    /// [`Totals::read`]: crate::ledger::Totals::read
    pub fn enter(&self, ledger: &Path) -> Result<String, String> {
        if self.whose.purpose == Purpose::Reproduction && self.whose.parent.is_none() {
            return Err("a reproduction names the run it repeats (--parent)".into());
        }
        let id = format!("import-{}", self.batch.trim());
        let ms = |d: Option<Duration>| d.map(|d| d.as_millis() as u64);
        let entry = Entry {
            author: self.whose.author.clone(),
            team: self.whose.team.clone(),
            purpose: self.whose.purpose.name().into(),
            label: self.whose.label.clone(),
            parent: self.whose.parent.clone(),
            build: self.build.clone(),
            machine: self.machine.clone(),
            logical: self.logical,
            status: "imported".into(),
            workers: self.workers,
            completed: self.completed,
            failed: self.failed,
            interrupted: 0,
            ticks: self.ticks,
            wall_ms: ms(self.wall),
            worker_ms: ms(self.busy),
        };
        let mut line = vec![
            ("record", Json::text("import")),
            ("run", Json::text(&id)),
            ("utc", Json::text(utc(now()))),
        ];
        line.extend(entry.fields());
        append_with(ledger, |held| accepted(held, Json::object(line)))?;
        Ok(id)
    }
}
