//! Hunter: move as a pack toward the best evidence of an enemy, stop to
//! fight inside reach. See this folder's README.md.

mod controller;

use controller::HunterUnit;
use krobots_sim::segment::{Controller, TeamProgram};
use krobots_sim::unit::UnitSpec;

/// The pack-hunting test team.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hunter;

impl TeamProgram for Hunter {
    fn name(&self) -> &str {
        "hunter"
    }

    fn version(&self) -> &str {
        "1"
    }

    /// The same controller for every unit, whatever its design or roster
    /// place: what a unit does depends on its weapons, which it reads from
    /// `view.spec` each tick.
    fn controller(&self, _: usize, _: &UnitSpec) -> Box<dyn Controller> {
        Box::new(HunterUnit {
            stuck: 0,
            escape: 0,
        })
    }
}
