//! Plays a schedule on several threads.
//!
//! A segment is a function of its job alone, so threads share nothing but
//! the next job's number. Results are handed on in the schedule's order
//! whatever order they finish in, so nothing written from them can depend
//! on the number of threads.

use crate::record::SegmentRecord;
use crate::schedule::{Job, Schedule};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

/// Plays one job to its end.
pub fn play_job(schedule: &Schedule, job: &Job) -> SegmentRecord {
    let mut s = schedule
        .set_up(job)
        .expect("every entry was checked when the schedule was made");
    s.run_to_end();
    SegmentRecord::of(schedule, job, &s)
}

/// Plays every job on `threads` threads, handing each result to `sink` in
/// the schedule's order as soon as it and all before it are in. Stops early
/// if `sink` fails.
pub fn play(
    schedule: &Schedule,
    threads: usize,
    mut sink: impl FnMut(SegmentRecord) -> Result<(), String>,
) -> Result<(), String> {
    let jobs = schedule.jobs();
    let next = AtomicUsize::new(0);
    let (send, results) = mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, jobs.len().max(1)) {
            let send = send.clone();
            let (jobs, next) = (&jobs, &next);
            scope.spawn(move || loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(n) else { return };
                // The receiver has gone: the sink failed.
                if send.send((n, play_job(schedule, job))).is_err() {
                    return;
                }
            });
        }
        drop(send);
        let mut waiting = BTreeMap::new();
        let mut due = 0;
        for (n, r) in results {
            waiting.insert(n, r);
            while let Some(r) = waiting.remove(&due) {
                sink(r)?;
                due += 1;
            }
        }
        Ok(())
    })
}

/// Half the machine's logical processors, at least one: the default, so
/// that a long run leaves the machine usable.
pub fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).max(1))
}
