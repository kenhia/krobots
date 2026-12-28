//! A run's output does not depend on how many threads played it.

use krobots_eval::play::play;
use krobots_eval::schedule::{Entry, Schedule};

fn lines(schedule: &Schedule, threads: usize) -> Vec<String> {
    let mut out = Vec::new();
    play(schedule, threads, |r| {
        out.push(r.json(schedule).to_string());
        Ok(())
    })
    .unwrap();
    out
}

#[test]
fn every_thread_count_writes_the_same_lines() {
    let entry = |s: &str| Entry::parse(s).unwrap();
    // Teams of very different cost, so that segments finish out of order.
    let schedule = Schedule::new(
        &[entry("hunter@Balanced"), entry("wanderer@Armed wall")],
        &[entry("hunter:opening-only@Scout net")],
        vec![(1, 2), (2, 3)],
        vec![1, 2],
        Some(300),
    )
    .unwrap();
    let one = lines(&schedule, 1);
    assert_eq!(one.len(), 16);
    for l in &one {
        let v: serde_json::Value = serde_json::from_str(l).expect("a JSON object");
        assert_eq!(v["record"], "segment");
    }
    for threads in [2, 5, 64] {
        assert_eq!(lines(&schedule, threads), one, "{threads} threads");
    }
}

#[test]
fn a_failed_write_stops_the_run() {
    let entry = |s: &str| Entry::parse(s).unwrap();
    let schedule = Schedule::new(
        &[entry("wanderer@Balanced")],
        &[entry("wanderer@Balanced")],
        vec![(1, 2)],
        (0..50).collect(),
        Some(50),
    )
    .unwrap();
    let mut taken = 0;
    let end = play(&schedule, 4, |_| {
        taken += 1;
        if taken == 3 {
            Err("disk full".into())
        } else {
            Ok(())
        }
    });
    assert_eq!((end, taken), (Err("disk full".to_string()), 3));
}
