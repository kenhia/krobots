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
//! Clock times, thread counts and machines are recorded here and nowhere
//! else, so a run's own output stays the same whoever plays it. The ledger
//! is not committed (it would make every build after a run `-dirty`);
//! [`Totals`] are, under `docs/eval/`.

use crate::json::Json;
use crate::play::Work;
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
    append_if(path, line, |_| Ok(()))
}

/// Appends one line if `check` accepts what the ledger already holds. Nobody
/// can add to it in between.
pub fn append_if(
    path: &Path,
    line: &Json,
    check: impl FnOnce(&str) -> Result<(), String>,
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
    let mut held = String::new();
    file.read_to_string(&mut held).map_err(io)?;
    check(&held)?;
    // A writer that died part way must not spoil this line as well.
    let torn = !held.is_empty() && !held.ends_with('\n');
    let line = format!("{}{line}\n", if torn { "\n" } else { "" });
    file.write_all(line.as_bytes()).map_err(io)?;
    file.sync_data().map_err(io)
    // Closing the file unlocks it.
}

/// Reads a whole ledger, waiting for anyone who is writing to it.
pub fn read(path: &Path) -> Result<String, String> {
    let io = |e: std::io::Error| format!("ledger {}: {e}", path.display());
    let mut file = std::fs::File::open(path).map_err(io)?;
    file.lock_shared().map_err(io)?;
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(io)?;
    Ok(text)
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

struct Run {
    /// Author, team, purpose.
    whose: [String; 3],
    /// Entered by hand rather than by the harness.
    imported: bool,
    /// Machine class, logical processors, workers.
    machine: String,
    logical: Option<u64>,
    workers: Option<u64>,
    sum: Sum,
}

/// A ledger, or several, read back.
#[derive(Default)]
pub struct Totals {
    runs: BTreeMap<String, Run>,
}

impl Totals {
    /// Adds one ledger's text. `name` is for error messages. The same run in
    /// two ledgers is refused, so nothing is counted twice.
    pub fn read(&mut self, name: &str, text: &str) -> Result<(), String> {
        let mut ended = BTreeSet::new();
        let mut here = BTreeSet::new();
        for (n, line) in (1..).zip(text.lines()) {
            let err = |why: &str| format!("{name} line {n}: {why}");
            let v: Value = serde_json::from_str(line).map_err(|e| err(&e.to_string()))?;
            let word = |k: &str| {
                let s = v[k].as_str().map(str::to_string);
                s.ok_or_else(|| err(&format!("no {k}")))
            };
            let number = |k: &str| v[k].as_u64().ok_or_else(|| err(&format!("no {k}")));
            let id = word("run")?;
            let record = word("record")?;
            if matches!(record.as_str(), "start" | "import") {
                let run = Run {
                    whose: [word("author")?, word("team")?, word("purpose")?],
                    imported: record == "import",
                    machine: word("machine")?,
                    logical: v["logical_processors"].as_u64(),
                    workers: None,
                    sum: Sum {
                        runs: 1,
                        unfinished: 1,
                        ..Sum::default()
                    },
                };
                if self.runs.insert(id.clone(), run).is_some() {
                    return Err(err(&format!("run {id} is already entered")));
                }
                here.insert(id.clone());
            }
            if record == "start" {
                continue;
            }
            if !matches!(record.as_str(), "progress" | "end" | "import") {
                return Err(err(&format!("unknown record {record:?}")));
            }
            let run = self.runs.get_mut(&id).filter(|_| here.contains(&id));
            let run = run.ok_or_else(|| err(&format!("run {id} has no start")))?;
            if ended.contains(&id) {
                return Err(err(&format!("run {id} had already ended")));
            }
            // Null says it was not measured; leaving it out is a mistake.
            let maybe = |k: &str| {
                if v.get(k).is_some_and(Value::is_null) {
                    Ok(None)
                } else {
                    number(k).map(Some)
                }
            };
            let (wall, busy) = (maybe("wall_ms")?, maybe("worker_ms")?);
            let segments = number("completed")? + number("failed")?;
            run.workers = maybe("workers")?;
            run.sum = Sum {
                runs: 1,
                errors: u64::from(record != "progress" && word("status")? == "error"),
                unfinished: u64::from(record == "progress"),
                completed: number("completed")?,
                failed: number("failed")?,
                interrupted: number("interrupted")?,
                ticks: number("ticks")?,
                wall_ms: wall.unwrap_or(0),
                untimed: u64::from(wall.is_none()),
                timed_segments: if wall.is_some() { segments } else { 0 },
                worker_ms: busy.unwrap_or(0),
                unmeasured: u64::from(busy.is_none()),
            };
            if record != "progress" {
                ended.insert(id);
            }
        }
        Ok(())
    }

    /// Everything added up.
    pub fn all(&self) -> Sum {
        let mut all = Sum::default();
        self.runs.values().for_each(|r| all.add(&r.sum));
        all
    }

    fn by<K: Ord>(&self, key: impl Fn(&Run) -> K) -> BTreeMap<K, Sum> {
        let mut out: BTreeMap<K, Sum> = BTreeMap::new();
        for r in self.runs.values() {
            out.entry(key(r)).or_default().add(&r.sum);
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
            let cells: Vec<String> = first
                .iter()
                .map(|c| c.replace('|', "\\|"))
                .chain(s.cells())
                .collect();
            format!("| {} |\n", cells.join(" | "))
        };
        out.push_str(&head(&["Author", "Team", "Purpose"]));
        for (whose, s) in self.by(|r| r.whose.clone()) {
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
        let load = |r: &Run| {
            let n = |x: Option<u64>| x.map_or("unknown".to_string(), |n| n.to_string());
            [
                r.machine.clone(),
                format!("{} of {}", n(r.workers), n(r.logical)),
                if r.imported { "hand" } else { "harness" }.to_string(),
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
             - **Rows entered by hand** come from `krobots-eval import`. Their times \
             were taken by hand or not at all, so they must not inform the \
             medium-load estimate. Use the harness's rows for that.\n\
             - **Unknown** counts the runs whose time nobody measured. They are in \
             no hours and no rate.\n\
             - **Machine hours** are wall time. **Worker hours** add up the time \
             every worker spent playing.\n\
             - **Segments an hour** is completed and failed segments over machine \
             hours. A segment's cost varies several times over with the rosters, so \
             compare ticks and hours too.\n",
        );
        out
    }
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
        let rate = (self.timed_segments * 3_600_000).checked_div(self.wall_ms);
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
/// [`Totals`] did not generate; a refused file is left as it was.
pub fn write_totals(ledgers: &[PathBuf], out: &Path) -> Result<(), String> {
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
    let shown = total(ledgers)?.markdown();
    std::fs::write(out, shown).map_err(|e| format!("{}: {e}", out.display()))
}

/// Adds up `ledgers`.
pub fn total(ledgers: &[PathBuf]) -> Result<Totals, String> {
    let mut totals = Totals::default();
    for l in ledgers {
        totals.read(&l.display().to_string(), &read(l)?)?;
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
            r#"{{"record":"start","run":"{run}","author":"claude","team":"{team}","purpose":"tuning","machine":"desk","logical_processors":20}}"#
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

    #[test]
    fn a_ledger_that_does_not_add_up_is_refused() {
        let read = |lines: &[String]| Totals::default().read("l", &lines.join("\n"));
        let e = read(&[start("a", "x"), start("a", "x")]).unwrap_err();
        assert!(e.contains("line 2") && e.contains("already entered"), "{e}");
        let end = work("end", "a", "complete", 1);
        assert!(read(std::slice::from_ref(&end))
            .unwrap_err()
            .contains("no start"));
        let twice = [start("a", "x"), end.clone(), end.clone()];
        assert!(read(&twice).unwrap_err().contains("already ended"));
        assert!(read(&["{".into()]).is_err());
        // The same ledger twice.
        let mut t = Totals::default();
        t.read("one", &start("a", "x")).unwrap();
        assert!(t.read("two", &start("a", "x")).is_err());
        assert!(t.read("three", &end).is_err());
    }

    #[test]
    fn an_unknown_cost_is_not_a_zero() {
        let import = |batch: &str, workers: &str, wall: &str| {
            format!(
                r#"{{"record":"import","run":"import-{batch}","author":"claude","team":"x","purpose":"tuning","machine":"desk","logical_processors":null,"status":"imported","workers":{workers},"completed":100,"failed":0,"interrupted":0,"ticks":600,"wall_ms":{wall},"worker_ms":null}}"#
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
        assert!(t.read("four", &short).unwrap_err().contains("no worker_ms"));
    }
}
