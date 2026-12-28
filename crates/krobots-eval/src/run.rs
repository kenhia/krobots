//! One run from start to finish: the output files, the ledger's lines, and
//! what happens when something goes wrong in between.

use crate::json::Json;
use crate::ledger::{append, ms, now, utc, work_fields, Attribution, Purpose};
use crate::markdown::summary;
use crate::output::{entries, entry_line, header, schedule_id, sha256, SeedSource};
use crate::play::{logical_processors, play, Work};
use crate::record::{gates, SegmentRecord};
use crate::report::Report;
use crate::schedule::{Schedule, HOLD_FIRE};
use crate::variant::VARIANTS_VERSION;
use krobots_run::BUILD;
use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::random::RANDOM_SERVICE_VERSION;
use krobots_sim::unit::Rules;
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The segments, the summary for machines, the summary for people.
pub const FILES: [&str; 3] = ["segments.jsonl", "summary.jsonl", "summary.md"];
/// Their digests, as `sha256sum` writes and checks them. This file's own
/// digest stands for the whole output.
pub const SUMS: &str = "SHA256SUMS";

/// How often a run notes its progress in the ledger. What a killed run did
/// after its last note is lost to the accounts.
const PROGRESS: Duration = Duration::from_secs(30);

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

/// Held-out seeds are for the held-out evaluation, or for checking one.
pub fn check_purpose(purpose: Purpose, seeds: &SeedSource) -> Result<(), String> {
    let held = seeds.kind == crate::seeds::Kind::HeldOut.name();
    match purpose {
        Purpose::Reproduction => Ok(()),
        p if (p == Purpose::HeldOut) == held => Ok(()),
        p => Err(format!(
            "a {} run cannot use {} seeds",
            p.name(),
            seeds.kind
        )),
    }
}

/// Plays `schedule` and writes its output, entering the run in the ledger
/// before the first segment and after the last, whatever happens between.
/// Refuses to touch output that is already there.
pub fn run(schedule: &Schedule, seeds: &SeedSource, how: &Conduct) -> Result<Outcome, String> {
    check_purpose(how.whose.purpose, seeds)?;
    let id = {
        let time = utc(now()).replace(['-', ':'], "");
        // Two runs begun in one second by two processes differ in the last
        // part; by one process, in the count.
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let which = &schedule_id(schedule)[..8];
        format!("{time}-{which}-{}-{n}", std::process::id())
    };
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
    append(&how.ledger, &start_line(&id, schedule, seeds, how, &out))?;

    let mut so_far = Progress {
        clock: Instant::now(),
        work: Work::default(),
        persisted: 0,
    };
    let end = carry_out(schedule, seeds, how, &id, &out, &mut so_far);
    let wall = so_far.clock.elapsed();
    let work = so_far.work;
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
    line.extend(work_fields(&work, so_far.persisted, wall));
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

fn start_line(
    id: &str,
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
    let mut line = vec![
        ("record", Json::text("start")),
        ("run", Json::text(id)),
        ("utc", Json::text(utc(now()))),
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
        ("seed_kind", Json::text(seeds.kind)),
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
        ("scheduled", Json::Int(schedule.jobs().len() as u64)),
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
    let create = |name: &str| {
        let path = out.join(name);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let mut file = create(FILES[0])?;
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
    let mut noted = Duration::ZERO;
    let (played, end) = play(schedule, how.threads, |r, so_far| {
        write(r.json(schedule))?;
        records.push(r);
        progress.persisted += 1;
        let wall = progress.clock.elapsed();
        if wall - noted >= PROGRESS {
            noted = wall;
            eprintln!("{} of {total} segments, {wall:.0?}", records.len());
            let mut line = vec![
                ("record", Json::text("progress")),
                ("run", Json::text(id)),
                ("utc", Json::text(utc(now()))),
            ];
            line.extend(work_fields(so_far, progress.persisted, wall));
            append(&how.ledger, &Json::object(line))?;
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
            let done = create(name)?.write_all(text.as_bytes());
            done.map_err(|e| format!("{name}: {e}"))?;
        }
        sums.push_str(&format!("{}  {name}\n", sha256(text.as_bytes())));
    }
    let done = create(SUMS)?.write_all(sums.as_bytes());
    done.map_err(|e| format!("{SUMS}: {e}"))?;
    Ok(sha256(sums.as_bytes()))
}

/// Runs made without the harness, entered by hand.
#[derive(Clone, Debug)]
pub struct Import {
    /// Whose they are and what for.
    pub whose: Attribution,
    /// The machine's class.
    pub machine: String,
    /// The build that played them, if known.
    pub build: Option<String>,
    /// Segments played to an official end.
    pub completed: u64,
    /// Failed segments.
    pub failed: u64,
    /// Ticks played.
    pub ticks: u64,
    /// Wall time.
    pub wall: Duration,
    /// Workers, and the time they spent together.
    pub workers: u64,
    /// See `workers`.
    pub busy: Duration,
}

impl Import {
    /// Enters it. Returns its identity.
    pub fn enter(&self, ledger: &Path) -> Result<String, String> {
        let id = format!(
            "{}-import-{}",
            utc(now()).replace(['-', ':'], ""),
            std::process::id()
        );
        let n = Json::Int;
        let mut line = vec![
            ("record", Json::text("import")),
            ("run", Json::text(&id)),
            ("utc", Json::text(utc(now()))),
        ];
        line.extend(self.whose.fields());
        line.extend([
            ("build", Json::option(self.build.clone(), Json::Text)),
            ("machine", Json::text(&self.machine)),
            ("status", Json::text("imported")),
            ("workers", n(self.workers)),
            ("completed", n(self.completed)),
            ("failed", n(self.failed)),
            ("interrupted", n(0)),
            ("ticks", n(self.ticks)),
            ("wall_ms", ms(self.wall)),
            ("worker_ms", ms(self.busy)),
        ]);
        append(ledger, &Json::object(line))?;
        Ok(id)
    }
}
