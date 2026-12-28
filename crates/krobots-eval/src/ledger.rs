//! The run ledger: what every run was for and what it cost (korg:5606).
//!
//! One JSON object a line, only ever appended to. A run writes a `start`
//! before its first segment, `progress` now and then, and an `end` whatever
//! became of it; all carry its run identity. A start without an end is a run
//! that was killed (or is still going): its work is counted as far as its
//! last progress line. Runs made with other tools are entered by hand with
//! an `import` line, named for the batch it enters, so that the same batch
//! cannot be entered twice. What nobody measured is `null`, never a guess.
//!
//! A mistake is put right by a `correction` line ([`correct`]), never by
//! editing. It names what it supersedes, and carries a whole replacement
//! entry, or none for a run that never happened. Only the end of a chain can
//! be superseded, so an entry has one history and one effective form. What a
//! run saw of the held-out seeds is read from its original line, which no
//! correction can change.
//!
//! A line that cannot be used is reported and skipped, never fatal: one bad
//! line must not cost the account of every other run.
//!
//! Clock times, thread counts and machines are recorded here and nowhere
//! else, so a run's own output stays the same whoever plays it. The ledger
//! is not committed (it would make every build after a run `-dirty`);
//! [`Totals`] are, under `docs/eval/`.

use crate::json::Json;
use crate::play::Work;
use crate::seeds::{is_reserved, Kind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The team name for a run that serves several teams at once. Its cost is
/// one cost and is entered once, under this name.
pub const SHARED: &str = "shared";

/// What a run was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Purpose {
    /// Trying a change to a team.
    Development,
    /// Searching for better settings.
    Tuning,
    /// Measuring a reference everything else is compared with.
    Baseline,
    /// The held-out evaluation of frozen programs.
    HeldOut,
    /// Playing an earlier run again to check it.
    Reproduction,
}

impl Purpose {
    /// Every purpose.
    pub const ALL: [Purpose; 5] = [
        Purpose::Development,
        Purpose::Tuning,
        Purpose::Baseline,
        Purpose::HeldOut,
        Purpose::Reproduction,
    ];

    /// Its name on the command line and in the ledger.
    pub fn name(self) -> &'static str {
        match self {
            Purpose::Development => "development",
            Purpose::Tuning => "tuning",
            Purpose::Baseline => "baseline",
            Purpose::HeldOut => "held-out",
            Purpose::Reproduction => "reproduction",
        }
    }

    /// The purpose with this name.
    pub fn named(s: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|p| p.name() == s).ok_or(format!(
            "no purpose named {s:?} ({})",
            Self::ALL.map(Self::name).join(", ")
        ))
    }
}

/// Whose run it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution {
    /// Who ran it.
    pub author: String,
    /// The team under development, or [`SHARED`].
    pub team: String,
    /// What it was for.
    pub purpose: Purpose,
    /// The experiment or iteration.
    pub label: String,
    /// The run this one repeats or retries.
    pub parent: Option<String>,
}

impl Attribution {
    /// Its fields, for a `start` or `import` line.
    pub fn fields(&self) -> Vec<(&'static str, Json)> {
        vec![
            ("author", Json::text(&self.author)),
            ("team", Json::text(&self.team)),
            ("purpose", Json::text(self.purpose.name())),
            ("label", Json::text(&self.label)),
            ("parent", Json::option(self.parent.clone(), Json::Text)),
        ]
    }
}

/// Milliseconds, as every duration in the ledger is written.
pub fn ms(d: Duration) -> Json {
    Json::Int(d.as_millis() as u64)
}

/// A [`Work`]'s fields, for a `progress` or `end` line. `persisted` is how
/// many segments' records reached the output file.
pub fn work_fields(work: &Work, persisted: u64, wall: Duration) -> Vec<(&'static str, Json)> {
    let n = Json::Int;
    vec![
        ("workers", n(work.workers as u64)),
        ("started", n(work.started)),
        ("completed", n(work.completed)),
        ("failed", n(work.failed)),
        ("interrupted", n(work.interrupted())),
        ("persisted", n(persisted)),
        ("ticks", n(work.ticks)),
        ("controller_calls", n(work.controller_calls)),
        ("coach_calls", n(work.coach_calls)),
        (
            "coach_calls_reaching_team_coach",
            n(work.coach_calls_reaching),
        ),
        ("wall_ms", ms(wall)),
        ("worker_ms", ms(work.busy)),
    ]
}

/// Seconds since 1970, UTC.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// `2026-12-28T09:24:08Z`.
pub fn utc(seconds: u64) -> String {
    let (days, s) = (seconds / 86400, seconds % 86400);
    // Days to a date in the proleptic Gregorian calendar, counting years
    // from March so that a leap day is a year's last.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// Appends one line. The file is locked from before the write until it is on
/// disk, so processes that share a ledger take turns.
pub fn append(path: &Path, line: &Json) -> Result<(), String> {
    append_with(path, |_| Ok(line.clone()))
}

/// Appends the line `make` gives for what the ledger already holds, if it
/// gives one. Nobody can add to the ledger in between.
pub fn append_with(
    path: &Path,
    make: impl FnOnce(&str) -> Result<Json, String>,
) -> Result<(), String> {
    let io = |e: std::io::Error| format!("ledger {}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    // Reading as well: Windows does not lock a file opened only to append.
    let mut file = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .open(path)
        .map_err(io)?;
    file.lock().map_err(io)?;
    let held = text_of(&mut file).map_err(io)?;
    let line = format!("{}{}\n", gap(&held), make(&held)?);
    file.write_all(line.as_bytes()).map_err(io)?;
    file.sync_data().map_err(io)
    // Closing the file unlocks it.
}

/// What goes between `held` and a new line: a writer that died part way must
/// not spoil the next line as well.
fn gap(held: &str) -> &'static str {
    if held.is_empty() || held.ends_with('\n') {
        ""
    } else {
        "\n"
    }
}

/// `line`, if a ledger holding `held` can take it: if [`Totals`] would use
/// it and not skip it.
pub fn accepted(held: &str, line: Json) -> Result<Json, String> {
    let text = format!("{held}{}{line}\n", gap(held));
    let mut t = Totals::default();
    t.read("ledger", &text)?;
    let last = text.lines().count();
    match t.skips.iter().find(|s| s.line == last) {
        Some(skip) => Err(format!("refused: {}", skip.why)),
        None => Ok(line),
    }
}

/// Reads a whole ledger, waiting for anyone who is writing to it.
pub fn read(path: &Path) -> Result<String, String> {
    let io = |e: std::io::Error| format!("ledger {}: {e}", path.display());
    let mut file = std::fs::File::open(path).map_err(io)?;
    file.lock_shared().map_err(io)?;
    text_of(&mut file).map_err(io)
}

/// Bytes that are not text spoil the line they are in and no other.
fn text_of(file: &mut std::fs::File) -> std::io::Result<String> {
    let mut held = Vec::new();
    file.read_to_end(&mut held)?;
    Ok(String::from_utf8_lossy(&held).into_owned())
}

/// Runs added up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sum {
    /// Runs.
    pub runs: u64,
    /// Runs that ended in an error.
    pub errors: u64,
    /// Runs with no end recorded.
    pub unfinished: u64,
    /// Segments played to an official end.
    pub completed: u64,
    /// Failed segments.
    pub failed: u64,
    /// Segments begun that came to no end.
    pub interrupted: u64,
    /// Ticks played.
    pub ticks: u64,
    /// Wall time, of the runs where it is known.
    pub wall_ms: u64,
    /// Runs whose wall time is not known.
    pub untimed: u64,
    /// Completed and failed segments of the runs whose wall time is known.
    pub timed_segments: u64,
    /// Time spent by every worker together, where it is known.
    pub worker_ms: u64,
    /// Runs whose worker time is not known.
    pub unmeasured: u64,
}

impl Sum {
    fn add(&mut self, o: &Sum) {
        self.runs += o.runs;
        self.errors += o.errors;
        self.unfinished += o.unfinished;
        self.completed += o.completed;
        self.failed += o.failed;
        self.interrupted += o.interrupted;
        self.ticks += o.ticks;
        self.wall_ms += o.wall_ms;
        self.untimed += o.untimed;
        self.timed_segments += o.timed_segments;
        self.unmeasured += o.unmeasured;
        self.worker_ms += o.worker_ms;
    }
}

/// One run's account, as entered or as corrected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Who ran it.
    pub author: String,
    /// The team under development.
    pub team: String,
    /// What it was for: a [`Purpose`]'s name.
    pub purpose: String,
    /// The experiment or iteration.
    pub label: String,
    /// The run it repeats.
    pub parent: Option<String>,
    /// The build that played it.
    pub build: Option<String>,
    /// The machine's class.
    pub machine: String,
    /// Its logical processors.
    pub logical: Option<u64>,
    /// How it ended: one of [`STATUSES`].
    pub status: String,
    /// Segments played at once.
    pub workers: Option<u64>,
    /// Segments played to an official end.
    pub completed: u64,
    /// Failed segments.
    pub failed: u64,
    /// Segments begun that came to no end.
    pub interrupted: u64,
    /// Ticks played.
    pub ticks: u64,
    /// Wall time, milliseconds.
    pub wall_ms: Option<u64>,
    /// The workers' time together, milliseconds.
    pub worker_ms: Option<u64>,
}

/// How an entry can have ended.
pub const STATUSES: [&str; 5] = [
    "complete",
    "complete-with-failed-segments",
    "error",
    "unfinished",
    "imported",
];

/// A bound on every count and time, far above any real one, so that a
/// mistyped figure cannot overflow the sums.
const MOST: u64 = 1_000_000_000_000;

/// A field that must be there, though it may be null.
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a Value, String> {
    v.get(k).ok_or(format!("no {k}"))
}

fn word(v: &Value, k: &str) -> Result<String, String> {
    let s = field(v, k)?.as_str().filter(|s| !s.trim().is_empty());
    s.map(str::to_string).ok_or(format!("{k} is not text"))
}

fn number(v: &Value, k: &str) -> Result<u64, String> {
    let n = field(v, k)?.as_u64().filter(|n| *n <= MOST);
    n.ok_or(format!("{k} is not a count"))
}

fn maybe<T>(
    v: &Value,
    k: &str,
    read: impl Fn(&Value, &str) -> Result<T, String>,
) -> Result<Option<T>, String> {
    // Null says it is not known; leaving it out is a mistake.
    if field(v, k)?.is_null() {
        Ok(None)
    } else {
        read(v, k).map(Some)
    }
}

impl Entry {
    /// Its fields, as in an `import` line and in a correction's replacement.
    pub fn fields(&self) -> Vec<(&'static str, Json)> {
        let n = Json::Int;
        let text = |s: &Option<String>| Json::option(s.clone(), Json::Text);
        vec![
            ("author", Json::text(&self.author)),
            ("team", Json::text(&self.team)),
            ("purpose", Json::text(&self.purpose)),
            ("label", Json::text(&self.label)),
            ("parent", text(&self.parent)),
            ("build", text(&self.build)),
            ("machine", Json::text(&self.machine)),
            ("logical_processors", Json::option(self.logical, n)),
            ("status", Json::text(&self.status)),
            ("workers", Json::option(self.workers, n)),
            ("completed", n(self.completed)),
            ("failed", n(self.failed)),
            ("interrupted", n(self.interrupted)),
            ("ticks", n(self.ticks)),
            ("wall_ms", Json::option(self.wall_ms, n)),
            ("worker_ms", Json::option(self.worker_ms, n)),
        ]
    }

    /// From a `start` line: nothing played yet, as far as anyone knows.
    fn started(v: &Value) -> Result<Self, String> {
        Ok(Self {
            author: word(v, "author")?,
            team: word(v, "team")?,
            purpose: word(v, "purpose")?,
            label: word(v, "label")?,
            parent: maybe(v, "parent", word)?,
            build: maybe(v, "build", word)?,
            machine: word(v, "machine")?,
            logical: maybe(v, "logical_processors", number)?,
            status: "unfinished".into(),
            workers: None,
            completed: 0,
            failed: 0,
            interrupted: 0,
            ticks: 0,
            wall_ms: None,
            worker_ms: None,
        })
    }

    /// With the work a `progress`, `end` or `import` line reports.
    fn worked(self, v: &Value, status: String) -> Result<Self, String> {
        if !STATUSES.contains(&status.as_str()) {
            return Err(format!("unknown status {status:?}"));
        }
        Ok(Self {
            status,
            workers: maybe(v, "workers", number)?,
            completed: number(v, "completed")?,
            failed: number(v, "failed")?,
            interrupted: number(v, "interrupted")?,
            ticks: number(v, "ticks")?,
            wall_ms: maybe(v, "wall_ms", number)?,
            worker_ms: maybe(v, "worker_ms", number)?,
            ..self
        })
    }

    /// From an `import` line or a replacement, which hold everything.
    fn whole(v: &Value) -> Result<Self, String> {
        let e = Self::started(v)?.worked(v, word(v, "status")?)?;
        if Purpose::named(&e.purpose)? == Purpose::Reproduction && e.parent.is_none() {
            return Err("a reproduction names the run it repeats".into());
        }
        Ok(e)
    }

    fn sum(&self) -> Sum {
        let segments = self.completed + self.failed;
        Sum {
            runs: 1,
            errors: u64::from(self.status == "error"),
            unfinished: u64::from(self.status == "unfinished"),
            completed: self.completed,
            failed: self.failed,
            interrupted: self.interrupted,
            ticks: self.ticks,
            wall_ms: self.wall_ms.unwrap_or(0),
            untimed: u64::from(self.wall_ms.is_none()),
            timed_segments: self.wall_ms.map_or(0, |_| segments),
            worker_ms: self.worker_ms.unwrap_or(0),
            unmeasured: u64::from(self.worker_ms.is_none()),
        }
    }

    /// This entry with `cost`'s cost: the machine and its processors, the
    /// workers, and both times.
    fn at_cost_of(&self, cost: &Entry) -> Entry {
        Entry {
            machine: cost.machine.clone(),
            logical: cost.logical,
            workers: cost.workers,
            wall_ms: cost.wall_ms,
            worker_ms: cost.worker_ms,
            ..self.clone()
        }
    }

    /// This entry with the costs that `to` changed from `from`.
    fn with_cost_changes(&self, from: &Entry, to: &Entry) -> Entry {
        fn pick<T: PartialEq + Clone>(own: &T, from: &T, to: &T) -> T {
            if from == to { own } else { to }.clone()
        }
        Entry {
            machine: pick(&self.machine, &from.machine, &to.machine),
            logical: pick(&self.logical, &from.logical, &to.logical),
            workers: pick(&self.workers, &from.workers, &to.workers),
            wall_ms: pick(&self.wall_ms, &from.wall_ms, &to.wall_ms),
            worker_ms: pick(&self.worker_ms, &from.worker_ms, &to.worker_ms),
            ..self.clone()
        }
    }

    /// Whether the machine, the load, the work and the times are the same.
    fn same_figures(&self, o: &Entry) -> bool {
        self.at_cost_of(o) == *self
            && (self.completed, self.failed, self.interrupted, self.ticks)
                == (o.completed, o.failed, o.interrupted, o.ticks)
    }

    /// Everything in it, for the list of corrections.
    fn describe(&self) -> String {
        let n = |x: Option<u64>| x.map_or("unknown".to_string(), |n| n.to_string());
        let or = |s: &Option<String>| s.clone().unwrap_or("unknown".into());
        format!(
            "{}, {}, {}, \"{}\"{}; build {}; {}: {} completed, {} failed, {} interrupted, \
             {} ticks; {}, {} workers of {}, wall {} ms, workers {} ms",
            self.author,
            self.team,
            self.purpose,
            self.label,
            self.parent
                .as_ref()
                .map_or(String::new(), |p| format!(", repeats {p}")),
            or(&self.build),
            self.status,
            self.completed,
            self.failed,
            self.interrupted,
            self.ticks,
            self.machine,
            n(self.workers),
            n(self.logical),
            n(self.wall_ms),
            n(self.worker_ms),
        )
    }
}

#[derive(Clone)]
struct Correction {
    /// Its line in the run's ledger.
    line: usize,
    id: String,
    supersedes: String,
    /// The original as the ledger had it at that line.
    then: Entry,
    by: String,
    utc: String,
    reason: String,
    /// `None` for a run that never happened.
    replacement: Option<Entry>,
}

struct Run {
    /// As first entered. Its later `progress` and `end` lines are part of
    /// it, whatever has been corrected since.
    original: Entry,
    /// Entered by hand rather than by the harness.
    imported: bool,
    /// The seeds its start line names; an import names none.
    seeds: Option<Vec<String>>,
    /// Whether that line calls them held out, or any is reserved.
    held_out: bool,
    /// Which ledger it is in, and the last line there that reports its work.
    ledger: usize,
    worked: usize,
    /// Every correction entered for it, in order.
    entered: Vec<Correction>,
    /// Those that keep the rules: each supersedes the one before, and the
    /// first the original.
    corrections: Vec<Correction>,
    /// What counts: `None` for a run that never happened.
    effective: Option<Entry>,
}

/// What is known of a run and the held-out seeds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Exposure {
    Seen,
    NotSeen,
    /// It repeats a run that is in none of the ledgers.
    Unknown,
}

/// A line that was not used.
#[derive(Clone)]
struct Skip {
    ledger: usize,
    line: usize,
    why: String,
}

impl Run {
    /// The last entry anyone gave for it, even if it was then removed.
    fn last_entry(&self) -> &Entry {
        let given = self.corrections.iter().rev();
        let given = given.filter_map(|c| c.replacement.as_ref()).next();
        self.effective.as_ref().or(given).unwrap_or(&self.original)
    }

    /// The identity a new correction has to supersede.
    fn end<'a>(&'a self, id: &'a str) -> &'a str {
        self.corrections.last().map_or(id, |c| &c.id)
    }

    /// Whether its effective figures are somebody's and not the harness's.
    fn by_hand(&self) -> bool {
        self.imported
            || self
                .effective
                .as_ref()
                .is_some_and(|e| !e.same_figures(&self.original))
    }
}

/// A ledger, or several, read back.
#[derive(Default)]
pub struct Totals {
    /// By the identity in the original line.
    runs: BTreeMap<String, Run>,
    /// The run every identity belongs to: a run's own, and its corrections'.
    owner: BTreeMap<String, String>,
    /// The ledgers' names.
    ledgers: Vec<String>,
    /// Lines that could not be read, or that make no sense where they are.
    unusable: Vec<Skip>,
    /// Those, and the corrections that break a rule.
    skips: Vec<Skip>,
}

/// Why a line was not taken.
enum Unusable {
    /// It is reported and skipped.
    Skip(String),
    /// The ledgers overlap: adding them up would count work twice.
    Overlap(String),
}

impl From<String> for Unusable {
    fn from(why: String) -> Self {
        Unusable::Skip(why)
    }
}

/// Whether a run saw held-out seeds, by its original line. An import names no
/// seeds: it did if it was for that, or repeats a run that did.
fn exposure(runs: &BTreeMap<String, Run>, owner: &BTreeMap<String, String>, id: &str) -> Exposure {
    let mut seen = BTreeSet::new();
    let mut id = id;
    while seen.insert(id) {
        let Some(run) = owner.get(id).and_then(|root| runs.get(root)) else {
            return Exposure::Unknown;
        };
        if run.held_out {
            return Exposure::Seen;
        }
        if run.seeds.is_some() {
            return Exposure::NotSeen;
        }
        if run.original.purpose == Purpose::HeldOut.name() {
            return Exposure::Seen;
        }
        match &run.original.parent {
            Some(parent) => id = parent,
            None => return Exposure::NotSeen,
        }
    }
    // Imports that repeat each other.
    Exposure::Unknown
}

/// Whether `c` may follow the corrections `run` already has.
fn judge(
    root: &str,
    run: &Run,
    c: &Correction,
    exposure: &impl Fn(&str) -> Exposure,
) -> Result<(), String> {
    let end = run.end(root);
    if end != c.supersedes {
        return Err(format!(
            "{} is not the end of its chain, which is {end}",
            c.supersedes
        ));
    }
    let saw = match exposure(root) {
        Exposure::NotSeen => None,
        Exposure::Seen => Some("saw held-out seeds"),
        Exposure::Unknown => {
            Some("repeats a run that is not here, so it may have seen held-out seeds")
        }
    };
    match (&c.replacement, saw) {
        (None, Some(saw)) => Err(format!("{root} {saw}, and no correction can remove that")),
        (Some(e), Some(saw)) if *e != c.then.at_cost_of(e) => Err(format!(
            "{root} {saw}: only its cost can be corrected (machine, processors, workers, wall \
             and worker time)"
        )),
        // The other way round it would claim an exposure that its original
        // line does not show, and that nothing would count.
        (Some(e), None) if e.purpose == Purpose::HeldOut.name() => Err(format!(
            "a correction cannot make {root} a held-out run; enter that work itself"
        )),
        (Some(e), None) if e.parent != run.original.parent => {
            match e.parent.as_deref().map(exposure) {
                None | Some(Exposure::NotSeen) => Ok(()),
                Some(Exposure::Seen) => Err(format!(
                    "a correction cannot make {root} repeat a held-out run; enter that work itself"
                )),
                Some(Exposure::Unknown) => Err(format!(
                    "the parent it gives {root} is not here, and may have seen held-out seeds"
                )),
            }
        }
        _ => Ok(()),
    }
}

impl Totals {
    /// Adds one ledger's text. `name` is for messages. A line that cannot be
    /// used is skipped and noted. The same run in two ledgers is an error, so
    /// that nothing is counted twice.
    ///
    /// Corrections are judged on everything read so far, afresh each time, so
    /// the order the ledgers come in decides nothing.
    pub fn read(&mut self, name: &str, text: &str) -> Result<(), String> {
        let ledger = self.ledgers.len();
        self.ledgers.push(name.to_string());
        let mut here = BTreeSet::new();
        let mut ended = BTreeSet::new();
        for (line, content) in (1..).zip(text.lines()) {
            match self.take(content, (ledger, line), &mut here, &mut ended) {
                Ok(()) => {}
                Err(Unusable::Skip(why)) => self.unusable.push(Skip { ledger, line, why }),
                Err(Unusable::Overlap(why)) => return Err(format!("{name} line {line}: {why}")),
            }
        }
        self.settle();
        Ok(())
    }

    /// The lines that were not used: where, and why.
    pub fn skipped(&self) -> Vec<String> {
        let show = |s: &Skip| format!("{} line {}: {}", self.ledgers[s.ledger], s.line, s.why);
        self.skips.iter().map(show).collect()
    }

    /// `here` holds the identities this ledger has entered, `ended` the runs
    /// whose end it has.
    fn take(
        &mut self,
        content: &str,
        (ledger, line): (usize, usize),
        here: &mut BTreeSet<String>,
        ended: &mut BTreeSet<String>,
    ) -> Result<(), Unusable> {
        let v: Value = serde_json::from_str(content).map_err(|e| e.to_string())?;
        let record = word(&v, "record")?;
        let id = word(&v, "run")?;
        let new = matches!(record.as_str(), "start" | "import" | "correction");
        if new && self.owner.contains_key(&id) {
            let why = format!("{id} is already entered");
            return Err(if here.contains(&id) {
                Unusable::Skip(why)
            } else {
                Unusable::Overlap(why)
            });
        }
        let root = match record.as_str() {
            "start" | "import" => {
                let imported = record == "import";
                let original = if imported {
                    Entry::whole(&v)?
                } else {
                    Entry::started(&v)?
                };
                let seeds: Option<Vec<String>> = v["seeds"].as_array().map(|s| {
                    let text = |s: &Value| s.as_str().map_or(s.to_string(), str::to_string);
                    s.iter().map(text).collect()
                });
                let reserved = |s: &String| s.parse().is_ok_and(is_reserved);
                let held_out = v["seed_kind"] == Kind::HeldOut.name()
                    || seeds.as_ref().is_some_and(|s| s.iter().any(reserved));
                if imported {
                    ended.insert(id.clone());
                }
                self.runs.insert(
                    id.clone(),
                    Run {
                        effective: Some(original.clone()),
                        original,
                        imported,
                        seeds,
                        held_out,
                        ledger,
                        worked: line,
                        entered: Vec::new(),
                        corrections: Vec::new(),
                    },
                );
                id.clone()
            }
            "progress" | "end" => {
                let run = self.runs.get_mut(&id).filter(|_| here.contains(&id));
                let run = run.ok_or(format!("run {id} has no start"))?;
                if ended.contains(&id) {
                    return Err(format!("run {id} had already ended").into());
                }
                let last = record == "end";
                let status = if last {
                    word(&v, "status")?
                } else {
                    "unfinished".to_string()
                };
                run.original = run.original.clone().worked(&v, status)?;
                run.worked = line;
                if last {
                    ended.insert(id);
                }
                return Ok(());
            }
            "correction" => self.correction(&id, &v, line, here)?,
            other => return Err(format!("unknown record {other:?}").into()),
        };
        self.owner.insert(id.clone(), root);
        here.insert(id);
        Ok(())
    }

    /// Enters a correction for [`Totals::settle`] to judge. Returns the run
    /// it is of.
    fn correction(
        &mut self,
        id: &str,
        v: &Value,
        line: usize,
        here: &BTreeSet<String>,
    ) -> Result<String, String> {
        let supersedes = word(v, "supersedes")?;
        // It can only name what is already there, so no chain can close on
        // itself.
        let root = self
            .owner
            .get(&supersedes)
            .filter(|_| here.contains(&supersedes))
            .ok_or(format!("{supersedes} is not in this ledger before it"))?
            .clone();
        let run = self.runs.get_mut(&root).expect("every owner is a run");
        let correction = Correction {
            line,
            id: id.to_string(),
            supersedes,
            then: run.original.clone(),
            by: word(v, "author")?,
            utc: word(v, "utc")?,
            reason: word(v, "reason")?,
            replacement: if field(v, "replacement")?.is_null() {
                None
            } else {
                let e = Entry::whole(&v["replacement"]);
                Some(e.map_err(|e| format!("its replacement: {e}"))?)
            },
        };
        run.entered.push(correction);
        Ok(root)
    }

    /// Judges every correction by what all the ledgers say together.
    fn settle(&mut self) {
        let mut runs = std::mem::take(&mut self.runs);
        let exposure: BTreeMap<String, Exposure> = {
            // Only original lines matter to it.
            let of = |id: &String| (id.clone(), exposure(&runs, &self.owner, id));
            self.owner.keys().map(of).collect()
        };
        let exposure = |id: &str| exposure.get(id).copied().unwrap_or(Exposure::Unknown);
        self.skips.clone_from(&self.unusable);
        for (root, run) in &mut runs {
            run.corrections.clear();
            for c in &run.entered {
                match judge(root, run, c, &exposure) {
                    Ok(()) => run.corrections.push(c.clone()),
                    Err(why) => self.skips.push(Skip {
                        ledger: run.ledger,
                        line: c.line,
                        why,
                    }),
                }
            }
            run.effective = match run.corrections.last() {
                None => Some(run.original.clone()),
                Some(c) => c.replacement.clone().map(|e| match exposure(root) {
                    Exposure::NotSeen => e,
                    // Only its cost was corrected. Its work is what it last
                    // reported itself, even after the correction.
                    _ => run.original.with_cost_changes(&c.then, &e),
                }),
            };
        }
        self.skips.sort_by_key(|s| (s.ledger, s.line));
        self.runs = runs;
    }

    fn exposure(&self, id: &str) -> Exposure {
        exposure(&self.runs, &self.owner, id)
    }

    /// Runs that reported more work after their last correction, where that
    /// leaves something wrong.
    fn went_on(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (id, run) in &self.runs {
            let Some(c) = run.corrections.last().filter(|c| c.line < run.worked) else {
                continue;
            };
            let times = |e: &Entry| (e.wall_ms, e.worker_ms);
            if self.exposure(id) == Exposure::NotSeen {
                out.push(format!("{id}: its later work is not counted"));
            } else if c.replacement.as_ref().map(times) != Some(times(&c.then)) {
                out.push(format!(
                    "{id}: its corrected times leave out its later work"
                ));
            }
        }
        out
    }

    /// Everything that counts, added up.
    pub fn all(&self) -> Sum {
        let mut all = Sum::default();
        self.effective().for_each(|(_, e)| all.add(&e.sum()));
        all
    }

    fn effective(&self) -> impl Iterator<Item = (&Run, &Entry)> {
        self.runs
            .values()
            .filter_map(|r| Some((r, r.effective.as_ref()?)))
    }

    fn by<K: Ord>(&self, key: impl Fn(&Run, &Entry) -> K) -> BTreeMap<K, Sum> {
        let mut out: BTreeMap<K, Sum> = BTreeMap::new();
        for (r, e) in self.effective() {
            out.entry(key(r, e)).or_default().add(&e.sum());
        }
        out
    }

    /// The totals by author, team and purpose, and by machine.
    pub fn markdown(&self) -> String {
        let mut out = format!("{GENERATED}\n");
        out.push_str(
            "# Run totals\n\n\
             Everything in the run ledger, unsuccessful work included. Made by \
             `krobots-eval totals`; do not edit it by hand. A run that served \
             several teams is entered once, under the team `shared`, so no row \
             repeats another's cost.\n\n\
             ## By author, team and purpose\n\n",
        );
        let head = |first: &[&str]| {
            let cells: Vec<&str> = first.iter().copied().chain(COLUMNS).collect();
            format!(
                "| {} |\n|{}\n",
                cells.join(" | "),
                " --- |".repeat(cells.len())
            )
        };
        let row = |first: &[String], s: &Sum| {
            let cells: Vec<String> = first.iter().map(|c| cell(c)).chain(s.cells()).collect();
            format!("| {} |\n", cells.join(" | "))
        };
        out.push_str(&head(&["Author", "Team", "Purpose"]));
        for (whose, s) in self.by(|_, e| [e.author.clone(), e.team.clone(), e.purpose.clone()]) {
            out.push_str(&row(&whose, &s));
        }
        out.push_str(&row(
            &["**All**".into(), String::new(), String::new()],
            &self.all(),
        ));
        out.push_str("\n## By machine and load\n\n");
        out.push_str(&head(&[
            "Machine",
            "Workers of logical processors",
            "Entered by",
        ]));
        let load = |r: &Run, e: &Entry| {
            let n = |x: Option<u64>| x.map_or("unknown".to_string(), |n| n.to_string());
            [
                e.machine.clone(),
                format!("{} of {}", n(e.workers), n(e.logical)),
                if r.by_hand() { "hand" } else { "harness" }.to_string(),
            ]
        };
        for (machine, s) in self.by(load) {
            out.push_str(&row(&machine, &s));
        }
        out.push_str(
            "\n- **Errors** are runs that stopped on an error; **unfinished** runs \
             have no end recorded (killed, or still going) and count as far as \
             their last progress line.\n\
             - **Failed** segments are failed runs of a team's program: played, but \
             without a result.\n\
             - **Rows entered by hand** come from `krobots-eval import`, or are runs \
             whose figures were corrected. Their times were taken by hand or not at \
             all, so they must not inform the \
             medium-load estimate. Use the harness's rows for that.\n\
             - **Unknown** counts the runs whose time nobody measured. They are in \
             no hours and no rate.\n\
             - **Machine hours** are wall time. **Worker hours** add up the time \
             every worker spent playing.\n\
             - **Segments an hour** is completed and failed segments over machine \
             hours. A segment's cost varies several times over with the rosters, so \
             compare ticks and hours too.\n",
        );
        self.show_exposure(&mut out);
        self.show_corrections(&mut out);
        for (what, note, lines) in [
            (
                "Corrected too early",
                "These runs went on after their last correction. Correct them again.",
                self.went_on(),
            ),
            (
                "Records skipped",
                "These lines could not be used, and nothing in them is counted.",
                self.skipped(),
            ),
        ] {
            if !lines.is_empty() {
                out.push_str(&format!("\n## {what}: {}\n\n{note}\n\n", lines.len()));
                for line in lines {
                    out.push_str(&format!("- {}\n", cell(&line)));
                }
            }
        }
        out
    }

    /// From the original lines, whatever was corrected.
    fn show_exposure(&self, out: &mut String) {
        out.push_str("\n## Held-out exposure\n\n");
        let runs: Vec<_> = self
            .runs
            .iter()
            .filter(|(id, _)| self.exposure(id) == Exposure::Seen)
            .collect();
        let unknown = self.runs.keys();
        let unknown: Vec<String> = unknown
            .filter(|id| self.exposure(id) == Exposure::Unknown)
            .map(|id| cell(id))
            .collect();
        if !unknown.is_empty() {
            out.push_str(&format!(
                "**Not known for {}**, which repeat a run in none of these ledgers: {}.\n\n",
                unknown.len(),
                unknown.join(", ")
            ));
        }
        if runs.is_empty() {
            out.push_str("No run is known to have seen held-out seeds.\n");
            return;
        }
        let seeds: BTreeSet<&String> = runs
            .iter()
            .filter_map(|(_, r)| r.seeds.as_ref())
            .flatten()
            .collect();
        out.push_str(&format!(
            "{} runs have seen held-out seeds, {} different ones that were recorded. As first \
             entered; no correction changes this.\n\n\
             | Run | Author | Team | Purpose | Build | Seeds |\n\
             | --- | --- | --- | --- | --- | --- |\n",
            runs.len(),
            seeds.len()
        ));
        for (id, r) in runs {
            let e = &r.original;
            let build = e.build.as_deref().unwrap_or("unknown");
            let seeds = r.seeds.as_ref();
            let seeds = seeds.map_or("not recorded".to_string(), |s| s.len().to_string());
            let cells = [id, &e.author, &e.team, &e.purpose, build, &seeds].map(cell);
            out.push_str(&format!("| {} |\n", cells.join(" | ")));
        }
    }

    fn show_corrections(&self, out: &mut String) {
        let mut by: BTreeMap<&str, u64> = BTreeMap::new();
        let all = || self.runs.values().flat_map(|r| &r.corrections);
        all().for_each(|c| *by.entry(&c.by).or_default() += 1);
        out.push_str(&format!("\n## Corrections: {}\n\n", all().count()));
        if by.is_empty() {
            out.push_str("None.\n");
            return;
        }
        out.push_str("| Corrected by | Corrections |\n| --- | --- |\n");
        for (who, n) in by {
            out.push_str(&format!("| {} | {n} |\n", cell(who)));
        }
        out.push_str(
            "\nEvery entry that was superseded, oldest first within its run. Only the last \
             form of a run counts above. For a run that saw held-out seeds, that is its \
             corrected costs with the work it last reported itself.\n\n\
             | Superseded | What it said | Reason | Replaced by | What it says | By | When |\n\
             | --- | --- | --- | --- | --- | --- | --- |\n",
        );
        let said =
            |e: Option<&Entry>| e.map_or("nothing: it never happened".into(), Entry::describe);
        for (id, r) in &self.runs {
            let mut was = (id, Some(&r.original));
            for c in &r.corrections {
                let now = (&c.id, c.replacement.as_ref());
                let cells = [
                    was.0,
                    &said(was.1),
                    &c.reason,
                    now.0,
                    &said(now.1),
                    &c.by,
                    &c.utc,
                ]
                .map(|c| cell(c));
                out.push_str(&format!("| {} |\n", cells.join(" | ")));
                was = now;
            }
        }
    }
}

/// Free text for a table cell or a list item: one line, and no markup that
/// could end the cell or hide what follows.
fn cell(s: &str) -> String {
    let one_line: Vec<&str> = s.split_whitespace().collect();
    one_line
        .join(" ")
        .replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace('<', "&lt;")
}

/// Appends a correction of `supersedes`, which is a run or the correction
/// that now stands for it. `change` is given the last entry made for the
/// run, and gives the whole replacement, or `None` if the run never
/// happened. All of it is settled under the ledger's lock, so a correction
/// that breaks a rule is never written. Returns the correction's identity.
pub fn correct(
    ledger: &Path,
    supersedes: &str,
    author: &str,
    reason: &str,
    change: impl FnOnce(&Entry) -> Result<Option<Entry>, String>,
) -> Result<String, String> {
    if !ledger.exists() {
        return Err(format!("ledger {}: there is none", ledger.display()));
    }
    let mut id = String::new();
    append_with(ledger, |held| {
        let mut entered = Totals::default();
        entered.read("ledger", held)?;
        let root = entered.owner.get(supersedes);
        let root = root.ok_or(format!("{supersedes} is not in this ledger"))?;
        let run = &entered.runs[root];
        let replacement = change(run.last_entry())?;
        if replacement == run.effective {
            return Err("this changes nothing".into());
        }
        let time = utc(now());
        let stem = format!("correction-{}", time.replace(['-', ':'], ""));
        id = (0..)
            .map(|n| format!("{stem}-{}-{n}", std::process::id()))
            .find(|id| !entered.owner.contains_key(id))
            .expect("there is always another number");
        let line = Json::object([
            ("record", Json::text("correction")),
            ("run", Json::text(&id)),
            ("supersedes", Json::text(supersedes)),
            ("author", Json::text(author)),
            ("utc", Json::text(time)),
            ("reason", Json::text(reason)),
            (
                "replacement",
                Json::option(replacement, |e| Json::object(e.fields())),
            ),
        ]);
        accepted(held, line)
    })?;
    Ok(id)
}

const COLUMNS: [&str; 10] = [
    "Runs",
    "Errors",
    "Unfinished",
    "Segments completed",
    "Failed",
    "Interrupted",
    "Ticks",
    "Machine hours",
    "Worker hours",
    "Segments an hour",
];

impl Sum {
    fn cells(&self) -> [String; 10] {
        // Hundredths of an hour, to the nearest.
        let hours = |ms: u64| {
            let h = (ms + 18_000) / 36_000;
            format!("{}.{:02}", h / 100, h % 100)
        };
        let known = |ms: u64, unknown: u64| match unknown {
            0 => hours(ms),
            n if n == self.runs => "unknown".to_string(),
            n => format!("{} and {n} unknown", hours(ms)),
        };
        let rate = (u128::from(self.timed_segments) * 3_600_000).checked_div(self.wall_ms.into());
        [
            self.runs.to_string(),
            self.errors.to_string(),
            self.unfinished.to_string(),
            self.completed.to_string(),
            self.failed.to_string(),
            self.interrupted.to_string(),
            self.ticks.to_string(),
            known(self.wall_ms, self.untimed),
            known(self.worker_ms, self.unmeasured),
            rate.map_or("none".to_string(), |r| r.to_string()),
        ]
    }
}

/// The first line of every file [`write_totals`] makes, and the only thing
/// that lets it replace one.
const GENERATED: &str = "<!-- generated by krobots-eval totals -->";

/// Adds up `ledgers` into the Markdown file `out`. Refuses anything that is
/// not Markdown, any of the ledgers under whatever name, and any file that
/// [`Totals`] did not generate; a refused file is left as it was. Returns
/// what a reader should know: lines skipped, and runs to correct again.
pub fn write_totals(ledgers: &[PathBuf], out: &Path) -> Result<Vec<String>, String> {
    let refuse = |why: &str| Err(format!("--out {}: {why}", out.display()));
    if out.extension().is_none_or(|e| e != "md") {
        return refuse("totals are Markdown; name a .md file");
    }
    if let Ok(real) = out.canonicalize() {
        if ledgers
            .iter()
            .any(|l| l.canonicalize().is_ok_and(|l| l == real))
        {
            return refuse("that is a ledger");
        }
        // Also catches what paths cannot show, such as a hard link.
        let text = std::fs::read(&real).map_err(|e| format!("{}: {e}", out.display()))?;
        if !text.starts_with(GENERATED.as_bytes()) {
            return refuse("it is there already and is not a totals file");
        }
    }
    let totals = total(ledgers)?;
    std::fs::write(out, totals.markdown()).map_err(|e| format!("{}: {e}", out.display()))?;
    let skipped = totals.skipped().into_iter().map(|s| format!("skipped {s}"));
    let went_on = totals.went_on().into_iter();
    let went_on = went_on.map(|s| format!("corrected too early: {s}"));
    Ok(skipped.chain(went_on).collect())
}

/// Adds up `ledgers`.
pub fn total(ledgers: &[PathBuf]) -> Result<Totals, String> {
    let mut totals = Totals::default();
    for (n, l) in (1..).zip(ledgers) {
        // The totals are published, so they number the ledgers rather than
        // say where they are.
        let text = read(l)?;
        let taken = totals.read(&format!("ledger {n}"), &text);
        taken.map_err(|e| format!("{}: {e}", l.display()))?;
    }
    Ok(totals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        for (s, shown) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_399, "2000-02-28T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_449_848, "2026-12-28T09:24:08Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            assert_eq!(utc(s), shown);
        }
    }

    fn start(run: &str, team: &str) -> String {
        format!(
            r#"{{"record":"start","run":"{run}","author":"claude","team":"{team}","purpose":"tuning","label":"l","parent":null,"build":null,"machine":"desk","logical_processors":20}}"#
        )
    }

    fn work(record: &str, run: &str, status: &str, completed: u64) -> String {
        format!(
            r#"{{"record":"{record}","run":"{run}","status":"{status}","workers":10,"completed":{completed},"failed":1,"interrupted":0,"ticks":600,"wall_ms":1800000,"worker_ms":3600000}}"#
        )
    }

    #[test]
    fn a_killed_run_and_an_erring_one_still_count() {
        let mut t = Totals::default();
        let text = [
            start("a", "x"),
            work("progress", "a", "", 5),
            work("end", "a", "complete", 9),
            start("b", "x"),
            work("progress", "b", "", 4),
            work("progress", "b", "", 6),
            start("c", SHARED),
            work("end", "c", "error", 2),
            start("d", SHARED),
        ]
        .join("\n");
        t.read("ledger", &text).unwrap();
        let all = t.all();
        assert_eq!((all.runs, all.errors, all.unfinished), (4, 1, 2));
        assert_eq!((all.completed, all.failed, all.ticks), (17, 3, 1800));
        let shown = t.markdown();
        let row = "| claude | x | tuning | 2 | 0 | 1 | 15 | 2 | 0 | 1200 | 1.00 | 2.00 | 17 |";
        assert!(shown.contains(row), "{shown}");
        assert!(shown.contains("| desk | 10 of 20 | harness |"), "{shown}");
        assert!(
            shown.contains("| desk | unknown of 20 | harness | 1 |"),
            "{shown}"
        );
    }

    /// The lines of `lines` that were skipped, and what was still counted.
    fn skipped(lines: &[String]) -> (Vec<String>, Sum) {
        let mut t = Totals::default();
        t.read("l", &lines.join("\n")).unwrap();
        (t.skipped(), t.all())
    }

    #[test]
    fn a_line_that_cannot_be_used_costs_nothing_else() {
        let good = [start("a", "x"), work("end", "a", "complete", 4)];
        for (bad, why) in [
            ("{\"torn".to_string(), "EOF"),
            ("[]".into(), "no record"),
            (start("a", "x"), "already entered"),
            (work("end", "a", "complete", 1), "already ended"),
            (work("end", "b", "complete", 1), "no start"),
            (work("ending", "a", "complete", 1), "unknown record"),
            (
                r#"{"record":"correction","run":"c"}"#.into(),
                "no supersedes",
            ),
        ] {
            let (skips, sum) = skipped(&[good[0].clone(), good[1].clone(), bad]);
            assert_eq!(skips.len(), 1);
            assert!(
                skips[0].starts_with("l line 3: ") && skips[0].contains(why),
                "{skips:?}"
            );
            assert_eq!((sum.runs, sum.completed), (1, 4));
        }
        let mut t = Totals::default();
        t.read("l", "{\n{").unwrap();
        assert!(t.markdown().contains("## Records skipped: 2"));
        // A figure too large to add up is a bad one.
        let huge = work("end", "a", "complete", u64::MAX);
        assert_eq!(skipped(&[start("a", "x"), huge]).0.len(), 1);
    }

    #[test]
    fn overlapping_ledgers_are_refused() {
        let mut t = Totals::default();
        t.read("one", &start("a", "x")).unwrap();
        let e = t.read("two", &start("a", "x")).unwrap_err();
        assert!(
            e.contains("two line 1") && e.contains("already entered"),
            "{e}"
        );
    }

    #[test]
    fn an_unknown_cost_is_not_a_zero() {
        let import = |batch: &str, workers: &str, wall: &str| {
            format!(
                r#"{{"record":"import","run":"import-{batch}","author":"claude","team":"x","purpose":"tuning","label":"l","parent":null,"build":null,"machine":"desk","logical_processors":null,"status":"imported","workers":{workers},"completed":100,"failed":0,"interrupted":0,"ticks":600,"wall_ms":{wall},"worker_ms":null}}"#
            )
        };
        let mut t = Totals::default();
        t.read("one", &import("a", "null", "null")).unwrap();
        t.read("two", &import("b", "3", "3600000")).unwrap();
        let shown = t.markdown();
        // 100 segments in the hour that is known, not 200.
        let row = "| 200 | 0 | 0 | 1200 | 1.00 and 1 unknown | unknown | 100 |";
        assert!(shown.contains(row), "{shown}");
        assert!(shown.contains("| desk | 3 of unknown | hand | 1 |"));
        assert!(shown.contains("| desk | unknown of unknown | hand | 1 |"));
        // The same batch in another ledger.
        let e = t.read("three", &import("a", "10", "5")).unwrap_err();
        assert!(e.contains("import-a is already entered"), "{e}");
        // Left out is not the same as unknown.
        let short = import("c", "1", "1").replace("\"worker_ms\":null", "\"x\":1");
        t.read("four", &short).unwrap();
        assert!(t.skipped()[0].contains("no worker_ms"), "{:?}", t.skipped());
    }

    fn entry(completed: u64) -> Entry {
        Entry {
            author: "claude".into(),
            team: "x".into(),
            purpose: "tuning".into(),
            label: "l".into(),
            parent: None,
            build: None,
            machine: "desk".into(),
            logical: Some(20),
            status: "complete".into(),
            workers: Some(10),
            completed,
            failed: 1,
            interrupted: 0,
            ticks: 600,
            wall_ms: Some(1_800_000),
            worker_ms: Some(3_600_000),
        }
    }

    /// A correction line, written by hand past every check.
    fn correction(id: &str, supersedes: &str, replacement: Option<Entry>) -> String {
        Json::object([
            ("record", Json::text("correction")),
            ("run", Json::text(id)),
            ("supersedes", Json::text(supersedes)),
            ("author", Json::text("astra")),
            ("utc", Json::text("2026-12-28T00:00:00Z")),
            ("reason", Json::text("mis|typed")),
            (
                "replacement",
                Json::option(replacement, |e| Json::object(e.fields())),
            ),
        ])
        .to_string()
    }

    #[test]
    fn only_the_last_form_of_a_run_counts_and_every_form_is_shown() {
        let mut lines = vec![
            start("a", "x"),
            work("end", "a", "complete", 4),
            start("b", "x"),
            work("end", "b", "complete", 100),
            correction("c1", "a", Some(entry(5))),
        ];
        let (skips, sum) = skipped(&lines);
        assert_eq!((skips.len(), sum.runs, sum.completed), (0, 2, 105));
        // Correcting the correction: it never happened after all.
        lines.push(correction("c2", "c1", None));
        assert_eq!(skipped(&lines).1.completed, 100);
        assert_eq!(skipped(&lines).1.runs, 1);
        // And again: it did.
        lines.push(correction("c3", "c2", Some(entry(7))));
        assert_eq!(skipped(&lines).1.completed, 107);
        let mut t = Totals::default();
        t.read("l", &lines.join("\n")).unwrap();
        let shown = t.markdown();
        assert!(shown.contains("## Corrections: 3"));
        assert!(shown.contains("| astra | 3 |"));
        for (from, was, to, now) in [
            ("a", "complete: 4 completed", "c1", "complete: 5 completed"),
            (
                "c1",
                "complete: 5 completed",
                "c2",
                "nothing: it never happened",
            ),
            (
                "c2",
                "nothing: it never happened",
                "c3",
                "complete: 7 completed",
            ),
        ] {
            let row = shown
                .lines()
                .find(|l| l.starts_with(&format!("| {from} |")))
                .unwrap();
            let cells: Vec<&str> = row.split(" | ").collect();
            assert!(cells[1].contains(was) && cells[4].contains(now), "{row}");
            assert_eq!((cells[2], cells[3]), ("mis\\|typed", to));
        }
        // Its figures are somebody's now, not the harness's.
        assert!(shown.contains("| desk | 10 of 20 | hand | 1 |"), "{shown}");
        assert!(shown.contains("| desk | 10 of 20 | harness | 1 |"));
    }

    #[test]
    fn branches_cycles_unknown_and_malformed_corrections_change_nothing() {
        let base = [
            start("a", "x"),
            work("end", "a", "complete", 4),
            correction("c1", "a", Some(entry(5))),
        ];
        let with = |more: &[String]| skipped(&[&base[..], more].concat());
        for (bad, why) in [
            (
                vec![correction("c2", "a", None)],
                "end of its chain, which is c1",
            ),
            (
                vec![correction("c2", "zz", None)],
                "zz is not in this ledger",
            ),
            (
                vec![correction("c2", "c2", None)],
                "c2 is not in this ledger",
            ),
            (
                // Two that name each other: neither has anything to stand on.
                vec![correction("c2", "c3", None), correction("c3", "c2", None)],
                "c3 is not in this ledger",
            ),
            (vec![correction("c1", "c1", None)], "already entered"),
            (vec![correction("a", "c1", None)], "already entered"),
            (
                vec![correction("c2", "c1", None).replace("mis|typed", " ")],
                "reason",
            ),
            (
                vec![correction("c2", "c1", None).replace("replacement", "x")],
                "no replacement",
            ),
            (
                vec![correction("c2", "c1", Some(entry(9))).replace("\"ticks\"", "\"x\"")],
                "its replacement: no ticks",
            ),
        ] {
            let (skips, sum) = with(&bad);
            assert_eq!(skips.len(), bad.len(), "{skips:?}");
            assert!(skips[0].contains(why), "{skips:?}");
            assert_eq!((sum.runs, sum.completed), (1, 5));
        }
        // Work reported after a correction is not silently lost.
        let mut lines = vec![
            start("a", "x"),
            correction("c", "a", Some(entry(5))),
            work("end", "a", "complete", 9),
        ];
        let read = |lines: &[String]| {
            let mut t = Totals::default();
            t.read("l", &lines.join("\n")).unwrap();
            assert_eq!(t.skipped(), Vec::<String>::new());
            t
        };
        let t = read(&lines);
        assert_eq!(t.all().completed, 5);
        assert!(t.markdown().contains("## Corrected too early: 1"));
        // Until it is corrected again.
        lines.push(correction("d", "c", Some(entry(9))));
        assert_eq!(read(&lines).all().completed, 9);
        assert!(!read(&lines).markdown().contains("too early"));
        // A correction reaches only into its own ledger.
        let mut t = Totals::default();
        t.read("one", &base[..2].join("\n")).unwrap();
        t.read("two", &correction("c1", "a", None)).unwrap();
        assert_eq!((t.skipped().len(), t.all().runs), (1, 1));
    }

    #[test]
    fn a_held_out_run_can_be_corrected_in_its_cost_and_nothing_else() {
        let seeds = |line: String, seeds: &str, kind: &str| {
            let more = format!("{{\"seeds\":[\"{seeds}\"],\"seed_kind\":\"{kind}\",");
            line.replacen('{', &more, 1)
        };
        let reserved = SEED.to_string();
        let import = |purpose: &str, parent: Option<&str>| {
            let mut line = vec![("record", Json::text("import")), ("run", Json::text("i"))];
            line.extend(
                Entry {
                    purpose: purpose.into(),
                    parent: parent.map(str::to_string),
                    ..entry(4)
                }
                .fields(),
            );
            Json::object(line).to_string()
        };
        let held = seeds(start("a", "x"), "5", "held-out");
        let exposures = [
            // By the kind it was run as, whatever its purpose.
            (vec![held.clone()], "a"),
            // By the seeds themselves, whatever they were called.
            (vec![seeds(start("a", "x"), &reserved, "development")], "a"),
            // An import has only its word, or the run it repeats.
            (vec![import("held-out", None)], "i"),
            (vec![held, import("reproduction", Some("a"))], "i"),
        ];
        for (mut lines, id) in exposures {
            if id == "a" {
                lines.push(work("end", "a", "complete", 4));
            }
            let mut t = Totals::default();
            t.read("l", &lines.join("\n")).unwrap();
            assert_eq!(t.skipped(), Vec::<String>::new());
            let was = t.runs[id].original.clone();
            let runs = t.all().runs;
            let seen = |t: &Totals| {
                t.runs
                    .keys()
                    .filter(|r| t.exposure(r) == Exposure::Seen)
                    .count() as u64
            };
            assert_eq!(seen(&t), runs);
            for (n, bad) in [
                None,
                Some(Entry {
                    purpose: "tuning".into(),
                    author: "z".into(),
                    ..was.clone()
                }),
                Some(Entry {
                    completed: 3,
                    ..was.clone()
                }),
                Some(Entry {
                    ticks: 1,
                    ..was.clone()
                }),
                Some(Entry {
                    build: Some("other".into()),
                    ..was.clone()
                }),
                Some(Entry {
                    parent: Some("other".into()),
                    ..was.clone()
                }),
            ]
            .into_iter()
            .enumerate()
            {
                t.read("l", "").unwrap();
                let text = [&lines[..], &[correction("c", id, bad)]].concat();
                let (skips, sum) = skipped(&text);
                assert_eq!(skips.len(), 1, "{n}");
                assert!(skips[0].contains("held-out seeds"), "{skips:?}");
                assert_eq!(sum, t.all());
            }
            let cost = Entry {
                machine: "laptop".into(),
                logical: Some(8),
                workers: None,
                wall_ms: Some(1),
                worker_ms: None,
                ..was
            };
            lines.push(correction("c", id, Some(cost)));
            let mut t = Totals::default();
            t.read("l", &lines.join("\n")).unwrap();
            assert_eq!(t.skipped(), Vec::<String>::new());
            assert_eq!((t.all().runs, seen(&t)), (runs, runs));
            let shown = t.markdown();
            assert!(
                shown.contains(&format!("{runs} runs have seen held-out seeds")),
                "{shown}"
            );
            assert!(
                shown.contains("| laptop | unknown of 8 | hand | 1 |"),
                "{shown}"
            );
        }
        // Nor can one turn an ordinary run into an exposure nobody counts.
        let claim = Entry {
            purpose: "held-out".into(),
            ..entry(4)
        };
        let (skips, _) = skipped(&[start("a", "x"), correction("c", "a", Some(claim))]);
        assert!(
            skips[0].contains("cannot make a a held-out run"),
            "{skips:?}"
        );
    }

    /// `line` as a start on seeds of this kind.
    fn on_seeds(line: String, kind: &str) -> String {
        let more = format!("{{\"seeds\":[\"5\"],\"seed_kind\":\"{kind}\",");
        line.replacen('{', &more, 1)
    }

    fn import(id: &str, e: Entry) -> String {
        let mut line = vec![("record", Json::text("import")), ("run", Json::text(id))];
        line.extend(e.fields());
        Json::object(line).to_string()
    }

    fn repeats(parent: &str) -> Entry {
        Entry {
            purpose: "reproduction".into(),
            parent: Some(parent.into()),
            ..entry(4)
        }
    }

    #[test]
    fn the_order_of_the_ledgers_decides_nothing() {
        let cost = Entry {
            wall_ms: Some(5),
            ..repeats("p")
        };
        let read = |ledgers: &[&String]| {
            let mut t = Totals::default();
            // Named for what they hold, so that only the order differs.
            for l in ledgers {
                t.read(if l.contains("import") { "b" } else { "a" }, l)
                    .unwrap();
            }
            t
        };
        for (kind, change, stands, alone) in [
            ("held-out", None, false, false),
            ("held-out", Some(entry(4)), false, false),
            ("held-out", Some(cost.clone()), true, true),
            // Its parent turns out to be ordinary. On its own that cannot be
            // known, and it is kept to its cost.
            ("development", None, true, false),
            ("development", Some(cost), true, true),
        ] {
            let parent = on_seeds(start("p", "x"), kind);
            let child = [import("i", repeats("p")), correction("c", "i", change)].join("\n");
            let one = read(&[&parent, &child]);
            let two = read(&[&child, &parent]);
            assert_eq!(one.markdown(), two.markdown());
            assert_eq!(one.skipped().is_empty(), stands, "{:?}", one.skipped());
            let seen = |t: &Totals, id: &str| t.exposure(id) == Exposure::Seen;
            for t in [&one, &two] {
                assert_eq!(t.runs["i"].corrections.len(), usize::from(stands));
                assert_eq!(seen(t, "i"), kind == "held-out");
            }
            let on_its_own = read(&[&child]);
            assert_eq!(on_its_own.skipped().is_empty(), alone);
            assert!(on_its_own.markdown().contains("**Not known for 1**"));
            // And the same is refused before it is written.
            let (held, line) = child.split_once('\n').unwrap();
            assert_eq!(accepted(held, Json::Raw(line.into())).is_ok(), alone);
        }
        // Nor can a correction claim a parent that nobody can look up.
        let e = accepted(
            &import("i", entry(4)),
            Json::Raw(correction("c", "i", Some(repeats("p")))),
        );
        assert!(e.unwrap_err().contains("may have seen held-out seeds"));
    }

    #[test]
    fn a_held_out_runs_work_is_what_it_last_reported() {
        let mut lines = vec![
            on_seeds(start("a", "x"), "held-out"),
            work("progress", "a", "", 4).replace("1800000", "1000"),
        ];
        let read = |lines: &[String]| {
            let mut t = Totals::default();
            t.read("l", &lines.join("\n")).unwrap();
            assert_eq!(t.skipped(), Vec::<String>::new());
            t
        };
        let then = read(&lines).runs["a"].original.clone();
        let machine = Entry {
            machine: "laptop".into(),
            ..then.clone()
        };
        lines.push(correction("c", "a", Some(machine.clone())));
        lines.push(work("end", "a", "complete", 9));
        // The machine as corrected; the work, and the time nobody corrected,
        // from the end line.
        let t = read(&lines);
        let e = t.runs["a"].effective.clone().unwrap();
        assert_eq!((e.machine.as_str(), e.completed), ("laptop", 9));
        assert_eq!(
            (e.status.as_str(), e.wall_ms),
            ("complete", Some(1_800_000))
        );
        assert_eq!(t.went_on(), Vec::<String>::new());
        // A time that was corrected stands, and is flagged.
        lines[2] = correction(
            "c",
            "a",
            Some(Entry {
                wall_ms: Some(7),
                ..machine
            }),
        );
        let t = read(&lines);
        assert_eq!((t.all().completed, t.all().wall_ms), (9, 7));
        assert!(t.went_on()[0].contains("its corrected times"));
        // Correcting it again starts from the work it ended with.
        let again = Entry {
            wall_ms: Some(8),
            ..t.runs["a"].last_entry().clone()
        };
        lines.push(correction("d", "c", Some(again)));
        let t = read(&lines);
        assert_eq!((t.all().completed, t.all().wall_ms), (9, 8));
        assert_eq!(t.went_on(), Vec::<String>::new());
    }

    #[test]
    fn an_imported_reproduction_names_its_parent() {
        let orphan = Entry {
            parent: None,
            ..repeats("p")
        };
        for lines in [
            vec![import("i", orphan.clone())],
            vec![import("i", entry(4)), correction("c", "i", Some(orphan))],
        ] {
            let (skips, sum) = skipped(&lines);
            assert_eq!(skips.len(), 1);
            assert!(skips[0].contains("a reproduction names"), "{skips:?}");
            assert_eq!(sum.runs, lines.len() as u64 - 1);
        }
    }

    #[test]
    fn changing_only_whose_it_was_keeps_the_measured_cost() {
        let lines = [start("a", "x"), work("end", "a", "complete", 4)];
        let was = skipped(&lines).1;
        let theirs = Entry {
            author: "astra".into(),
            team: "y".into(),
            purpose: "development".into(),
            label: "m".into(),
            build: Some("b".into()),
            ..entry(4)
        };
        let mut t = Totals::default();
        let c = correction("c", "a", Some(theirs));
        t.read("l", &[&lines[..], &[c]].concat().join("\n"))
            .unwrap();
        assert_eq!(t.all(), was);
        let shown = t.markdown();
        assert!(shown.contains("| astra | y | development | 1 |"), "{shown}");
        // Still the harness's own measurement, so it informs the estimate.
        assert!(
            shown.contains("| desk | 10 of 20 | harness | 1 |"),
            "{shown}"
        );
        assert!(!shown.contains("| hand |"));
    }

    /// On the committed held-out list. It is only named here, never played.
    const SEED: u64 = 49704133;
}
