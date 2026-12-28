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

/// What an opening-only team does with its own coach after tick 0.
///
/// **A choice for the council.** The design says the coach "issues the full
/// coach's opening orders on tick 0, then leaves every slot unchanged"; it
/// does not say whether the team's coach still runs. Neither choice can
/// change play: the orders are dropped either way, and the coach's stream is
/// its own ("Drawing from one program's stream cannot advance or alter any
/// other program's stream", ruleset v11 §10.3). What differs is the record
/// (coach draws, the coach's declared state) and the time it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterOpening {
    /// The team's coach is not called again: no more draws, and its declared
    /// state stays as the opening left it.
    Idle,
    /// The team's coach is called every coach period, on the real
    /// observations and standing orders, and its orders are dropped.
    CalledAndDropped,
}

/// The choice in force.
pub const AFTER_OPENING: AfterOpening = AfterOpening::Idle;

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
        self.field_with(program, AFTER_OPENING)
    }

    fn field_with(
        self,
        program: Box<dyn TeamProgram>,
        after: AfterOpening,
    ) -> Box<dyn TeamProgram> {
        match self {
            Variant::Full => program,
            variant => Box::new(Fielded {
                program,
                variant,
                after,
                name: OnceCell::new(),
            }),
        }
    }

    /// How many of the engine's `calls` to the team's coach slot reached the
    /// team's own coach. The engine counts a call each time it asks, and it
    /// asks an opening-only team every coach period like any other.
    pub fn calls_reaching_the_team(self, calls: u64) -> u64 {
        match (self, AFTER_OPENING) {
            (Variant::Autonomous, _) => 0,
            (Variant::OpeningOnly, AfterOpening::Idle) => calls.min(1),
            (Variant::OpeningOnly, AfterOpening::CalledAndDropped) | (Variant::Full, _) => calls,
        }
    }
}

/// A team fielded without some or all of its coaching.
struct Fielded {
    program: Box<dyn TeamProgram>,
    variant: Variant,
    after: AfterOpening,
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
            after: self.after,
        }))
    }
}

/// The team's coach on tick 0; nothing after.
struct OpeningOnly {
    coach: Box<dyn Coach>,
    after: AfterOpening,
}

impl Coach for OpeningOnly {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        // "The coach runs once on tick 0 and once every K ticks thereafter"
        // (ruleset v11 §8, T1): its first call is always tick 0's.
        if view.tick == 0 {
            self.coach.orders(view, slots, draws);
        } else if self.after == AfterOpening::CalledAndDropped {
            self.coach.orders(view, &mut vec![None; slots.len()], draws);
        }
    }

    /// The team's coach's own declaration. The wrapper keeps nothing: what
    /// it does depends on the tick alone.
    fn replay_state(&self) -> Vec<u64> {
        self.coach.replay_state()
    }
}

#[cfg(test)]
mod tests;
