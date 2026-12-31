//! krobots teams: the code that plays the game.
//!
//! The crate README.md is the guide: the layout, what a team may use, and
//! how to add one. In short:
//!
//! - `internal/` holds the reference teams [`Wanderer`] and [`Hunter`]
//!   and the competitors [`Longwatch`], [`Switchback`], [`Firefly`] and [`Pharos`].
//!   Managers may read the reference teams and must leave opposing code alone.
//! - Each manager's team will have its own folder, `<model_tag>_<team_name>`.
//! - This file is the registry: [`Program`] names every team the runner and
//!   the window can field, and builds it.
//!
//! The crate depends on `krobots-api` only, so a team can use only what
//! the rules give a team program (README.md, "What a team may use"); the
//! compiler holds that boundary ([`boundary`]).

// Results are the same on every machine, and on every run: `krobots_api::maths`
// replaces the standard library's sines and their relatives, and ordered
// collections replace the hashed ones (clippy.toml has the lists). `forbid`,
// so that no `#[allow]` in a team's code can lift it.
#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
// No `extern "C"` door back to the platform's maths either (or anywhere else).
#![forbid(unsafe_code)]

mod boundary;
pub mod internal;

pub use internal::firefly::Firefly;
pub use internal::hunter::Hunter;
pub use internal::longwatch::Longwatch;
pub use internal::pharos::Pharos;
pub use internal::switchback::Switchback;
pub use internal::wanderer::Wanderer;

use krobots_api::program::TeamProgram;

/// A team program, by name: the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    /// [`Wanderer`].
    Wanderer,
    /// [`Hunter`].
    Hunter,
    /// [`Longwatch`].
    Longwatch,
    /// [`Switchback`].
    Switchback,
    /// [`Firefly`].
    Firefly,
    /// [`Pharos`].
    Pharos,
}

impl Program {
    /// Every registered program, in the order help text lists them.
    pub const ALL: [Program; 6] = [
        Program::Wanderer,
        Program::Hunter,
        Program::Longwatch,
        Program::Switchback,
        Program::Firefly,
        Program::Pharos,
    ];

    /// The name a command line uses for it.
    pub fn name(self) -> &'static str {
        match self {
            Program::Wanderer => "wanderer",
            Program::Hunter => "hunter",
            Program::Longwatch => "longwatch",
            Program::Switchback => "switchback",
            Program::Firefly => "firefly",
            Program::Pharos => "pharos",
        }
    }

    /// By its name, as [`Program::name`] gives it.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    /// Every registered name, comma separated, for help and error text.
    pub fn names() -> String {
        Self::ALL.map(Program::name).join(", ")
    }

    /// A fresh instance of the program. `holds_fire` is for the scripted
    /// life-cycle demonstration, which plays every team as a Wanderer that
    /// never fires; other programs ignore it.
    pub fn build(self, holds_fire: bool) -> Box<dyn TeamProgram> {
        match self {
            Program::Wanderer => Box::new(Wanderer { holds_fire }),
            Program::Hunter => Box::new(Hunter),
            Program::Longwatch => Box::new(Longwatch),
            Program::Switchback => Box::new(Switchback),
            Program::Firefly => Box::new(Firefly),
            Program::Pharos => Box::new(Pharos),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The registry name is the name the program records with every result;
    /// if they ever differ, a result would name a program nobody can field.
    #[test]
    fn registry_names_match_the_programs() {
        for p in Program::ALL {
            assert_eq!(p.build(false).name(), p.name());
            assert_eq!(Program::named(p.name()), Some(p));
        }
        assert_eq!(Program::named("nobody"), None);
        assert_eq!(
            Program::names(),
            "wanderer, hunter, longwatch, switchback, firefly, pharos"
        );
    }
}
