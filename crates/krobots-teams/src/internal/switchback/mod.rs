//! Switchback. Armed reconnaissance and two groups of direct-fire units.
//! See README.md for the order protocol and the autonomous fallback.

mod coach;
mod controller;
mod navigation;

#[cfg(test)]
mod tests;

use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::maths;
use krobots_api::program::{Arena, Coach, CoachSetup, Controller, TeamProgram, UnitSetup};
use krobots_api::sensing::{Observation, Picture, TeamLabel, UnitState};

/// Switchback's coach and its per-unit pilots.
#[derive(Default, Debug, Clone, Copy)]
pub struct Switchback;

impl TeamProgram for Switchback {
    fn name(&self) -> &str {
        "switchback"
    }
    fn version(&self) -> &str {
        "2"
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(controller::Pilot::default())
    }
    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(coach::Captain::new(setup.roster.len())))
    }
}

// A search order gives the opening leg of an ongoing patrol. The other
// orders have short leases so that stale commitments cannot survive reboot.
const SEARCH: u8 = 5;
const STAGE: u8 = 6;
const RESERVE: usize = 8;

fn side(i: usize) -> f64 {
    if i.is_multiple_of(2) {
        -1.0
    } else {
        1.0
    }
}

fn normal(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}

fn unit(d: Vec2) -> Vec2 {
    let len = d.len();
    if len < 1e-8 {
        Vec2::default()
    } else {
        d * (1.0 / len)
    }
}

fn inside(a: &Arena, p: Vec2) -> Vec2 {
    let bound = |x, extent| {
        let inset = maths::min(22.0, extent * 0.25);
        maths::clamp(x, inset, extent - inset)
    };
    Vec2::new(bound(p.x, a.width), bound(p.y, a.height))
}

fn centre(a: &Arena) -> Vec2 {
    Vec2::new(a.width * 0.5, a.height * 0.5)
}

fn live(o: &Observation) -> bool {
    matches!(
        o.state,
        UnitState::Active { protected: false } | UnitState::Stunned
    )
}

// Consider both kinds of report. The age of the position in a lob report
// is measured from launch. Histories are in event order, so only scan the
// recent suffix. A reported shooter is a search lead, never a contact ID.
fn shot(p: &Picture, tick: u32, from: Vec2, age: u32) -> Option<Vec2> {
    let recent = tick.saturating_sub(age);
    let reveals = p
        .reveals
        .iter()
        .rev()
        .take_while(|r| r.tick >= recent)
        .map(|r| (r.tick, r.pos));
    let hits = p
        .hit_reports
        .iter()
        .rev()
        .take_while(|h| h.impact_tick >= recent)
        .filter(|h| h.launch_tick >= recent)
        .map(|h| (h.launch_tick, h.launch_pos));
    reveals
        .chain(hits)
        .min_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| from.dist(a.1).total_cmp(&from.dist(b.1)))
                .then_with(|| a.1.x.total_cmp(&b.1.x))
                .then_with(|| a.1.y.total_cmp(&b.1.y))
        })
        .map(|(_, pos)| pos)
}

fn cells<'a>(p: &'a Picture, a: &'a Arena) -> impl Iterator<Item = Vec2> + 'a {
    p.broadcasts
        .last()
        .into_iter()
        .flat_map(|b| &b.teams)
        .filter(|(t, _)| *t != TeamLabel(0))
        .flat_map(|(_, cs)| cs)
        .map(|c| c.centre(a.width, a.height))
}

// Strong preference for firing units over spec scouts, but no knowledge
// of an opponent's loadout or IP.
fn priority(size: SizeClass) -> f64 {
    match size {
        SizeClass::XS => -240.0,
        SizeClass::S => 0.0,
        SizeClass::M => 75.0,
        SizeClass::L => 110.0,
    }
}
