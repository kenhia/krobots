//! The evaluation harness: what does a coach add?
//!
//! It plays a matrix of teams over a list of competition seeds, both gate
//! assignments of each gate pair, and fields any team as **autonomous** (no
//! coach), **opening only** (the coach's tick-0 orders and nothing after)
//! or **full**. The design is Astra's
//! (`sprints/planning/ruleset/reviews/ken-1220b-astra.md`, section D).
//!
//! - [`variant`]: the three variants, as a wrapper around any
//!   `TeamProgram`.
//! - [`schedule`]: entries, pairings, gate pairs and the canonical order of
//!   the segments.
//! - [`seeds`]: seed lists, development and held-out.
//! - [`play`]: plays the schedule on any number of threads, with the same
//!   answer for every number.
//! - [`record`]: what is kept of a segment, and its JSON line.
//! - [`output`]: the run's header and entry lines, and digests.
//! - [`round`]: two segments make a round; placement points (ruleset §1).
//! - [`stats`] and [`student`]: means and 95% intervals over seeds.
//! - [`report`] and [`markdown`]: the summary, for machines and for people.
//! - [`ledger`]: what every run cost and what it was for.
//! - [`run`]: one run from start to finish.
//!
//! It never changes the simulation or a team's code.

// Results are the same on every machine and every run (CLAUDE.md, "Gotchas";
// clippy.toml has the lists). `forbid`, so that no `#[allow]` further in can
// lift it.
#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
#![forbid(unsafe_code)]

pub mod json;
pub mod ledger;
pub mod markdown;
pub mod output;
pub mod play;
pub mod record;
pub mod report;
pub mod round;
pub mod run;
pub mod schedule;
pub mod seeds;
pub mod stats;
pub mod student;
pub mod variant;
