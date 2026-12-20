//! Wanderer: patrol a ring, look, and shoot whatever is in range. The
//! simplest team that exercises the whole game. See this folder's
//! README.md.

mod controller;

use controller::{WandererUnit, WAYPOINTS};
use krobots_sim::segment::{Controller, TeamProgram};
use krobots_sim::unit::UnitSpec;

/// The drive-look-and-shoot test team.
///
/// The engine asks a [`TeamProgram`] for one controller per unit as the unit
/// deploys. Wanderer gives every unit the same controller whatever its
/// design, and staggers their patrols by roster place.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wanderer {
    /// Never fire: the scripted life-cycle demonstration holds fire so its
    /// script is the only source of hits. A test switch, not a tactic.
    pub holds_fire: bool,
}

impl TeamProgram for Wanderer {
    /// Recorded with every result.
    fn name(&self) -> &str {
        "wanderer"
    }

    /// Recorded with every result. Change it whenever the team's behaviour
    /// changes, so two results from different behaviour never look alike.
    fn version(&self) -> &str {
        "2"
    }

    fn controller(&self, roster_index: usize, _: &UnitSpec) -> Box<dyn Controller> {
        Box::new(WandererUnit {
            holds_fire: self.holds_fire,
            // Each unit starts at a different waypoint, so the team spreads
            // round the ring instead of travelling as a queue.
            next: roster_index % WAYPOINTS.len(),
            stuck: 0,
            escape: 0,
        })
    }
}
