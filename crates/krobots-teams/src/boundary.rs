//! The boundary the compiler holds for team code (ruleset v11 §6.2, §9.4;
//! sprint 006, review T9 and its "Information boundary" acceptance test).
//!
//! This crate depends on `krobots-api` and nothing else, so the simulator,
//! the field, the rules engine, the runner and the window cannot be named
//! from team code at all. The negative tests below are compiled as doc
//! tests of this crate, with exactly its dependencies, and each must fail
//! to compile. The error code on each is documentation only: stable
//! rustdoc accepts any compile error (checked: a wrong code still passes),
//! so each negative test is one line, and the positive test after them
//! shows the same harness does reach the api, so a failure is the boundary
//! and not a broken harness. The authoritative check of the dependency
//! graph itself is `crates/krobots-run/tests/boundary.rs`, which reads
//! Cargo's parsed metadata: kept outside this crate so that it needs no
//! dependency to be tested.
//!
//! The simulator is not a dependency, so its paths do not resolve:
//!
//! ```compile_fail,E0433
//! use krobots_sim::segment::Segment;
//! ```
//!
//! ```compile_fail,E0433
//! use krobots_sim::field::Field; // the whole field, obstacles and gates
//! ```
//!
//! ```compile_fail,E0433
//! use krobots_sim::unit::Rules; // the rules engine
//! ```
//!
//! ```compile_fail,E0432
//! use krobots_sim::reference; // reference fields and opponents' rosters
//! ```
//!
//! Nor can it be reached by naming the crate directly, although a
//! workspace build leaves its library in the same target directory:
//!
//! ```compile_fail,E0463
//! extern crate krobots_sim;
//! ```
//!
//! ```compile_fail,E0463
//! extern crate krobots_run;
//! ```
//!
//! The api holds no engine types under any path:
//!
//! ```compile_fail,E0432
//! use krobots_api::segment::Segment;
//! ```
//!
//! ```compile_fail,E0432
//! use krobots_api::sensing::TeamPicture; // the engine's identity maps
//! ```
//!
//! ```compile_fail,E0432
//! use krobots_api::sensing::UnitUid; // engine unit identities
//! ```
//!
//! A coach has no unit of its own, no private firing results and no
//! refusal notices (ruleset v11 §6.2 [agreed]; acceptance test
//! "Information boundary": "The coach cannot read private firing results"):
//!
//! ```compile_fail,E0609
//! fn f(v: &krobots_api::program::CoachView) { let _ = v.results; }
//! ```
//!
//! ```compile_fail,E0609
//! fn f(v: &krobots_api::program::CoachView) { let _ = v.me; }
//! ```
//!
//! ```compile_fail,E0609
//! fn f(v: &krobots_api::program::CoachView) { let _ = v.refused; }
//! ```
//!
//! A controller has its own standing order and nobody else's ("Controllers
//! cannot read other controllers' orders"):
//!
//! ```compile_fail,E0609
//! fn f(v: &krobots_api::program::View) { let _ = v.orders; }
//! ```
//!
//! A random stream supplies draws and nothing else: it cannot be printed,
//! cloned, seeded, reset or swapped for another, and the engine's stream
//! is not nameable (ref-10 §6; T13 test "Interface isolation"):
//!
//! ```compile_fail,E0277
//! fn f(d: &mut dyn krobots_api::random::Draws) { let _ = format!("{d:?}"); }
//! ```
//!
//! ```compile_fail,E0599
//! fn f(d: &mut dyn krobots_api::random::Draws) { let _ = d.clone(); }
//! ```
//!
//! ```compile_fail,E0599
//! fn f(d: &mut dyn krobots_api::random::Draws) { d.seed(7); }
//! ```
//!
//! ```compile_fail,E0599
//! fn f(d: &mut dyn krobots_api::random::Draws) { d.reset(); }
//! ```
//!
//! ```compile_fail,E0432
//! use krobots_api::random::Stream;
//! ```
//!
//! A program borrows its stream for one call and cannot keep it (Astra,
//! sprint 006 checkpoint 2, J7 "Interface isolation"); rustc refuses it as
//! a lifetime error, which has no error code:
//!
//! ```compile_fail
//! use krobots_api::movement::MoveCommand;
//! use krobots_api::program::{Controller, FireRequest, View};
//! use krobots_api::random::Draws;
//! struct Keeper<'a> {
//!     kept: Option<&'a mut dyn Draws>,
//! }
//! impl<'a> Controller for Keeper<'a> {
//!     fn command(&mut self, _: &View, draws: &mut dyn Draws) -> MoveCommand {
//!         self.kept = Some(draws);
//!         MoveCommand { target_speed: 0.0, turn: 0.0 }
//!     }
//!     fn fire(&mut self, _: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
//!         Vec::new()
//!     }
//! }
//! ```
//!
//! What a team may use, through the same harness:
//!
//! ```
//! use krobots_api::helpers::{heading_to, signed_turn};
//! use krobots_api::orders::{Order, Target, UnitOrder};
//! use krobots_api::program::{
//!     Coach, CoachSetup, CoachView, Controller, Mechanics, RosterEntry, TeamProgram, UnitSetup,
//!     View,
//! };
//! use krobots_api::random::Draws;
//! use krobots_api::sensing::{BroadcastCell, Picture};
//! let _ = (heading_to, signed_turn, BroadcastCell::of);
//! let _ = std::mem::size_of::<(Picture, Mechanics, RosterEntry, Order, Target, UnitOrder)>();
//! fn takes(_: &dyn TeamProgram, _: &dyn Controller, _: &dyn Coach, _: &UnitSetup, _: &View) {}
//! fn reads(v: &CoachView, s: &CoachSetup, d: &mut dyn Draws) -> usize {
//!     v.orders.len() + s.roster.len() + (d.unit_f64() * 2.0) as usize + d.next_u64() as usize % 2
//! }
//! fn mine(v: &View) -> Option<u32> {
//!     let _standing: &Order = v.order;
//!     v.refused
//! }
//! let _ = (takes, reads, mine);
//! ```
