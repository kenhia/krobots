//! The three variants of a team, as a wrapper around any [`TeamProgram`]
//! (`reviews/ken-1220b-astra.md` §D):
//!
//! | Variant | Coach | What it measures |
//! | --- | --- | --- |
//! | Autonomous | none | what the controllers achieve alone |
//! | Opening only | the full coach's tick-0 orders, then every slot left unchanged | the value of deployment and initial planning |
//! | Full | the ordinary coach throughout | the added value of adaptive coaching |
//!
//! The hardware and deployment order are the roster's, which is not the
//! wrapper's business. Every controller is the team's own, built by the
//! team's own program from the same setup: nothing tells it which variant it
//! plays in. A controller can only notice that its order never changes.
//!
//! **Full is the team itself, not a wrapper,** so a full entry plays, hashes
//! and is recorded exactly as `krobots-run` would play it. The other two are
//! recorded under their own program name, `hunter:opening-only` for
//! Hunter's, with the team's version unchanged.
//!
//! **The opening draw.** A coach's random stream is derived from the segment
//! seed, the entrant and the role (`krobots_sim::random`), and not from the
//! program's name. So under matched conditions (the same competition seed,
//! gates and entrant identities) opening only and full draw the same words
//! on tick 0.
//!
//! **After tick 0 the team's coach does nothing**, in opening only: no more
//! orders, draws or replay declarations (council, sprint 011 checkpoint 1).
//! The engine still asks every coach period and still collects a
//! declaration each time; the wrapper answers with the one it kept from the
//! opening. So the cost of an opening-only run is the cost of the opening.

use krobots_sim::orders::Order;
use krobots_sim::segment::{
    Coach, CoachSetup, CoachView, Controller, Draws, TeamProgram, UnitSetup,
};
use std::cell::OnceCell;

/// How a team is fielded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Variant {
    /// No coach.
    Autonomous,
    /// The coach's opening orders and nothing after.
    OpeningOnly,
    /// The team as written.
    Full,
}

/// The version of this wrapper's behaviour, recorded with every run: change
/// it if what a variant means changes.
pub const VARIANTS_VERSION: &str = "krobots-variants-1";

impl Variant {
    /// All three, from no coaching to all of it.
    pub const ALL: [Variant; 3] = [Variant::Autonomous, Variant::OpeningOnly, Variant::Full];

    /// Its name on the command line and in every record.
    pub fn name(self) -> &'static str {
        match self {
            Variant::Autonomous => "autonomous",
            Variant::OpeningOnly => "opening-only",
            Variant::Full => "full",
        }
    }

    /// By its name.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.name() == name)
    }

    /// `program`, fielded as this variant.
    pub fn field(self, program: Box<dyn TeamProgram>) -> Box<dyn TeamProgram> {
        match self {
            Variant::Full => program,
            variant => Box::new(Fielded {
                program,
                variant,
                name: OnceCell::new(),
            }),
        }
    }

    /// How many of the engine's `calls` reached the order method of the
    /// team's own coach. The engine counts a call each time it asks, and it
    /// asks an opening-only team every coach period like any other. A
    /// program without a coach is never asked, so `calls` and this are zero.
    pub fn calls_reaching_the_team(self, calls: u64) -> u64 {
        match self {
            Variant::Autonomous => 0,
            Variant::OpeningOnly => calls.min(1),
            Variant::Full => calls,
        }
    }
}

/// A team fielded without some or all of its coaching.
struct Fielded {
    program: Box<dyn TeamProgram>,
    variant: Variant,
    /// The recorded name, made on the engine's first request: asking the
    /// team for its own name is a program operation, so it happens only
    /// where the engine guards it (ruleset v11 §8, J1).
    name: OnceCell<String>,
}

impl TeamProgram for Fielded {
    fn name(&self) -> &str {
        self.name
            .get_or_init(|| format!("{}:{}", self.program.name(), self.variant.name()))
    }

    fn version(&self) -> &str {
        self.program.version()
    }

    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        self.program.controller(setup)
    }

    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        if self.variant == Variant::Autonomous {
            return None;
        }
        let coach = self.program.coach(setup)?;
        Some(Box::new(OpeningOnly {
            coach,
            opened: false,
            declared: OnceCell::new(),
        }))
    }
}

/// The team's coach on tick 0; nothing after.
struct OpeningOnly {
    coach: Box<dyn Coach>,
    /// Whether the opening call has returned.
    opened: bool,
    /// The team's coach's declaration straight after the opening call. It is
    /// taken when the engine first asks for it, not before, so that a panic
    /// in it is the declaration's failure and not the call's.
    declared: OnceCell<Vec<u64>>,
}

impl Coach for OpeningOnly {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        // "The coach runs once on tick 0 and once every K ticks thereafter"
        // (ruleset v11 §8, T1): its first call is always tick 0's.
        if !self.opened {
            self.coach.orders(view, slots, draws);
            self.opened = true;
        }
    }

    /// The team's coach's own declaration: at construction, then straight
    /// after the opening, then that one again for the rest of the segment.
    /// The coach is not called in between, so its state cannot have changed.
    fn replay_state(&self) -> Vec<u64> {
        if self.opened {
            self.declared
                .get_or_init(|| self.coach.replay_state())
                .clone()
        } else {
            self.coach.replay_state()
        }
    }
}

#[cfg(test)]
mod tests;
