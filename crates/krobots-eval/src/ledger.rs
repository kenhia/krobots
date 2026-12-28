//! The run ledger: what every run was for and what it cost (korg:5606).
//!
//! One JSON object a line, only ever appended to. A run writes a `start`
//! before its first segment, `progress` now and then, and an `end` whatever
//! became of it; all carry its run identity. A start without an end is a run
//! that was killed (or is still going): its work is counted as far as its
//! last progress line. Runs made with other tools are entered by hand with
//! an `import` line.
//!
//! Clock times, thread counts and machines are recorded here and nowhere
//! else, so a run's own output stays the same whoever plays it. The ledger
//! is not committed (it would make every build after a run `-dirty`);
//! [`Totals`] are, under `docs/eval/`.

use crate::json::Json;
use crate::play::Work;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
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

/// Appends one line.
pub fn append(path: &Path, line: &Json) -> Result<(), String> {
    let io = |e: std::io::Error| format!("ledger {}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(io)?;
    // One write, so that two runs sharing a ledger do not mix lines.
    file.write_all(format!("{line}\n").as_bytes()).map_err(io)?;
    file.sync_data().map_err(io)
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
    /// Wall time.
    pub wall_ms: u64,
    /// Time spent by every worker together.
    pub worker_ms: u64,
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
        self.worker_ms += o.worker_ms;
    }
}

struct Run {
    /// Author, team, purpose.
    whose: [String; 3],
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
            run.workers = Some(number("workers")?);
            run.sum = Sum {
                runs: 1,
                errors: u64::from(record != "progress" && word("status")? == "error"),
                unfinished: u64::from(record == "progress"),
                completed: number("completed")?,
                failed: number("failed")?,
                interrupted: number("interrupted")?,
                ticks: number("ticks")?,
                wall_ms: number("wall_ms")?,
                worker_ms: number("worker_ms")?,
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
        let mut out = String::from(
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
        out.push_str(&head(&["Machine", "Workers of logical processors"]));
        let load = |r: &Run| {
            let n = |x: Option<u64>| x.map_or("?".to_string(), |n| n.to_string());
            [
                r.machine.clone(),
                format!("{} of {}", n(r.workers), n(r.logical)),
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
        let rate = ((self.completed + self.failed) * 3_600_000).checked_div(self.wall_ms);
        [
            self.runs.to_string(),
            self.errors.to_string(),
            self.unfinished.to_string(),
            self.completed.to_string(),
            self.failed.to_string(),
            self.interrupted.to_string(),
            self.ticks.to_string(),
            hours(self.wall_ms),
            hours(self.worker_ms),
            rate.map_or("none".to_string(), |r| r.to_string()),
        ]
    }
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
        assert!(shown.contains("| desk | 10 of 20 |"), "{shown}");
        assert!(shown.contains("| desk | ? of 20 | 1 |"), "{shown}");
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
}
