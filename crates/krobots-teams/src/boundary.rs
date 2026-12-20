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
//! and not a broken harness. [`tests::the_teams_crate_depends_on_the_api_alone`]
//! checks the manifest itself.
//!
//! The simulator is not a dependency, so its paths do not resolve:
//!
//! ```compile_fail,E0432
//! use krobots_sim::segment::Segment;
//! ```
//!
//! ```compile_fail,E0432
//! use krobots_sim::field::Field; // the whole field, obstacles and gates
//! ```
//!
//! ```compile_fail,E0432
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
//! What a team may use, through the same harness:
//!
//! ```
//! use krobots_api::helpers::{heading_to, signed_turn};
//! use krobots_api::program::{Controller, Mechanics, RosterEntry, TeamProgram, UnitSetup, View};
//! use krobots_api::sensing::{BroadcastCell, Picture};
//! let _ = (heading_to, signed_turn, BroadcastCell::of);
//! let _ = std::mem::size_of::<(Picture, Mechanics, RosterEntry)>();
//! fn takes(_: &dyn TeamProgram, _: &dyn Controller, _: &UnitSetup, _: &View) {}
//! let _ = takes;
//! ```

#[cfg(test)]
mod tests {
    /// The manifest names `krobots-api` and nothing else, in every
    /// dependency table. A dev-dependency on the simulator would put it
    /// back within reach of this crate's tests and doc tests, which would
    /// silently turn the negative tests above into passes for the wrong
    /// reason, so it is refused too.
    #[test]
    fn the_teams_crate_depends_on_the_api_alone() {
        let manifest = include_str!("../Cargo.toml");
        let deps = manifest
            .split("[dependencies]")
            .nth(1)
            .expect("a [dependencies] table");
        let names: Vec<&str> = deps
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| l.split('=').next().unwrap_or("").trim())
            .collect();
        assert_eq!(
            names,
            ["krobots-api"],
            "krobots-teams may depend on krobots-api only"
        );
        for table in ["[dev-dependencies]", "[build-dependencies]", "[target."] {
            assert!(
                !manifest.contains(table),
                "krobots-teams must not have {table}"
            );
        }
    }
}
