//! Hunter: move as a pack toward the best evidence of an enemy, stop to
//! fight inside reach, with a coach that picks one focus target, the
//! opening approach and who falls back. See this folder's README.md.

mod coach;
mod controller;
pub mod group;

use coach::HunterCoach;
use controller::HunterUnit;
use krobots_api::program::{Coach, CoachSetup, Controller, TeamProgram, UnitSetup};

/// The pack-hunting test team.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hunter;

impl TeamProgram for Hunter {
    fn name(&self) -> &str {
        "hunter"
    }

    /// Version 2 (sprint 006): the coach, and controllers that follow its
    /// orders. One version names the coach and every controller together
    /// (ruleset v11 §10.3, T16).
    fn version(&self) -> &str {
        "2"
    }

    /// The same controller for every unit, whatever its design or roster
    /// place: what a unit does depends on its weapons, which it reads from
    /// `view.spec` each tick.
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(HunterUnit {
            stuck: 0,
            escape: 0,
            escape_left: false,
        })
    }

    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(HunterCoach::new(setup)))
    }
}
