//! Plays a schedule on several threads.
//!
//! A segment is a function of its job alone, so threads share nothing but
//! the next job's number. Results are handed on in the schedule's order
//! whatever order they finish in, so nothing written from them can depend
//! on the number of threads. What the work cost ([`Work`]) does, and is
//! counted apart: as each segment is played, not as its result is handed on.

use crate::record::SegmentRecord;
use crate::schedule::{Job, Schedule};
use krobots_run::Status;
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

/// What was played, whether or not its results were kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Threads that ran.
    pub workers: usize,
    /// Segments begun.
    pub started: u64,
    /// Segments played to an official end.
    pub completed: u64,
    /// Segments that ended as failed runs.
    pub failed: u64,
    /// Ticks played in the completed and failed segments.
    pub ticks: u64,
    /// Controller calls in them.
    pub controller_calls: u64,
    /// The engine's coach calls in them.
    pub coach_calls: u64,
    /// The coach calls that reached a team's own coach.
    pub coach_calls_reaching: u64,
    /// The time every thread spent playing, added up.
    pub busy: Duration,
}

impl Work {
    /// Segments begun that came to no end at all.
    pub fn interrupted(&self) -> u64 {
        self.started - self.completed - self.failed
    }

    /// Adds one finished segment.
    pub fn add(&mut self, r: &SegmentRecord, took: Duration) {
        if r.status == Status::Failed {
            self.failed += 1;
        } else {
            self.completed += 1;
        }
        self.ticks += u64::from(r.ticks);
        for t in &r.teams {
            self.controller_calls += t.controller_calls;
            self.coach_calls += t.coaching.calls;
            self.coach_calls_reaching += t.coaching.reached;
        }
        self.busy += took;
    }
}

/// Plays one job to its end.
pub fn play_job(schedule: &Schedule, job: &Job) -> SegmentRecord {
    let mut s = schedule
        .set_up(job)
        .expect("every entry was checked when the schedule was made");
    s.run_to_end();
    SegmentRecord::of(schedule, job, &s)
}

/// Plays every job on up to `threads` threads (never more than there are
/// jobs), handing each result to `sink` in the schedule's order as soon as
/// it and all before it are in, with the work done by then. Stops early if `sink` fails or the simulator
/// itself panics; a team program's panic is a failed run, which is a result
/// like any other. Always says what was played.
pub fn play(
    schedule: &Schedule,
    threads: usize,
    mut sink: impl FnMut(SegmentRecord, &Work) -> Result<(), String>,
) -> (Work, Result<(), String>) {
    let jobs = schedule.jobs();
    let workers = threads.clamp(1, jobs.len().max(1));
    let next = AtomicUsize::new(0);
    let work = Mutex::new(Work {
        workers,
        ..Work::default()
    });
    let count = |f: &dyn Fn(&mut Work)| f(&mut work.lock().expect("no thread panics holding it"));
    let (send, results) = mpsc::channel();
    let end = std::thread::scope(|scope| {
        for _ in 0..workers {
            let send = send.clone();
            let (jobs, next, count) = (&jobs, &next, &count);
            scope.spawn(move || loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(n) else { return };
                count(&|w| w.started += 1);
                let start = Instant::now();
                let played = catch_unwind(AssertUnwindSafe(|| play_job(schedule, job)));
                let took = start.elapsed();
                match &played {
                    Ok(r) => count(&|w| w.add(r, took)),
                    Err(_) => count(&|w| w.busy += took),
                }
                let broken = played.is_err();
                let sent = send.send((
                    n,
                    played.map_err(|_| format!("the simulator panicked playing {job:?}")),
                ));
                // The run is over: the simulator broke, or the receiver has gone.
                if broken || sent.is_err() {
                    return;
                }
            });
        }
        drop(send);
        let mut waiting = BTreeMap::new();
        let mut due = 0;
        for (n, r) in results {
            waiting.insert(n, r?);
            while let Some(r) = waiting.remove(&due) {
                let so_far = *work.lock().expect("no thread panics holding it");
                sink(r, &so_far)?;
                due += 1;
            }
        }
        Ok(())
    });
    (work.into_inner().expect("no thread panics holding it"), end)
}

/// The machine's logical processors.
pub fn logical_processors() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// Half the logical processors, at least one: the default, so that a long
/// run leaves the machine usable.
pub fn default_threads() -> usize {
    (logical_processors() / 2).max(1)
}
