//! Longwatch: a screen of scouts finds the enemy, lob units shoot at what
//! it finds from out of reach, and beam guards keep attackers off them. See
//! this folder's README.md.

mod coach;
mod controller;
mod fire;
mod nav;
mod sight;
#[cfg(test)]
mod tests;

use coach::LongwatchCoach;
use controller::LongwatchUnit;
use krobots_api::program::{Coach, CoachSetup, Controller, TeamProgram, UnitSetup};

/// The scouting-led indirect-fire team.
#[derive(Clone, Copy, Debug, Default)]
pub struct Longwatch;

impl TeamProgram for Longwatch {
    fn name(&self) -> &str {
        "longwatch"
    }

    /// One version names the coach and every controller together (ruleset
    /// §10.3, T16): change either and change this.
    fn version(&self) -> &str {
        "1"
    }

    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(LongwatchUnit::new())
    }

    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(LongwatchCoach::new(setup)))
    }
}
