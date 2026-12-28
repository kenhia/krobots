//! The krobots team interface: everything a team's code may use.
//!
//! A manager's team depends on this crate and nothing else (ruleset v11
//! §6.2, §9.4; the sprint 006 boundary, review T9). It holds the team
//! program and controller contracts, what they are given and what they give
//! back, the public design and mechanics data, plain geometry, and a few
//! helpers. The simulator, the field, competition setup, random machinery,
//! hidden identities, scoring records and the viewer are in other crates,
//! and nothing here is a handle, conversion or callback that reaches them:
//! this crate's one dependency is private arithmetic (`libm`, behind
//! [`maths`]) and is never re-exported, so no type reachable from it can be
//! anything but its own or the standard library's.
//!
//! - [`program`]: [`program::TeamProgram`], [`program::Coach`],
//!   [`program::Controller`], the [`program::CoachView`] and
//!   [`program::View`] they read and what they return.
//! - [`orders`]: the coach's orders.
//! - [`random`]: [`random::Draws`], a program's borrowed private random
//!   stream.
//! - [`sensing`]: the team picture and the records in it.
//! - [`unit`] and [`catalogue`]: built designs and the component catalogue.
//! - [`config`]: the match parameters and movement constants.
//! - [`geom`], [`movement`] and [`helpers`]: geometry, the heading
//!   convention, headings and turns, broadcast cells.
//! - [`maths`]: sine, arctangent and the rest, the same on every machine;
//!   the standard library's are not, and a lint bans them.
//! - [`clearance`]: the distance from a point or segment to one discovered
//!   obstacle block (scout controller specification `scout-1` §4.1).
//!
//! The rules are `sprints/planning/ruleset/ruleset.md` (draft v12) and the
//! numbers `sprints/planning/reference-config/reference-config.md` (ref-12).

// Results are the same on every machine: the standard library's sines and
// their relatives are not, so `krobots_api::maths` replaces them (clippy.toml
// has the list). `forbid`, so that no `#[allow]` further in can lift it.
#![forbid(clippy::disallowed_methods)]

pub mod catalogue;
pub mod clearance;
pub mod config;
pub mod geom;
pub mod helpers;
pub mod maths;
pub mod movement;
pub mod orders;
pub mod program;
pub mod random;
pub mod sensing;
pub mod unit;

/// The ruleset draft this build follows. Every recorded result carries it,
/// because results are only comparable within one rules version.
pub const RULES_VERSION: &str = "draft-12";

pub use config::CONFIG_VERSION;
