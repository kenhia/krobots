//! Pharos, two Lamps with short-range backup and an all-round Keeper.
mod coach;
mod gunner;
mod helm;

use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::maths;
use krobots_api::program::{Arena, Coach, CoachSetup, Controller, TeamProgram, UnitSetup};
use krobots_api::sensing::{Observation, Picture, TeamLabel, UnitState};

pub struct Pharos;

impl TeamProgram for Pharos {
    fn name(&self) -> &str {
        "pharos"
    }
    fn version(&self) -> &str {
        "4"
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(coach::Signal))
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(gunner::Gunner::default())
    }
}

fn unit(d: Vec2) -> Vec2 {
    d * (1. / maths::max(0.01, d.len()))
}
fn side(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}
fn bound(a: &Arena, p: Vec2) -> Vec2 {
    Vec2::new(
        maths::clamp(p.x, 0., a.width),
        maths::clamp(p.y, 0., a.height),
    )
}

// A recent contact beats an anonymous flash. Scouts are the last things
// to pursue while the other side still has armed units.
fn quarry(p: &Picture, tick: u32, from: Vec2) -> Option<&Observation> {
    let cost = |o: &Observation| {
        from.dist(o.pos)
            + 2. * (tick - o.tick) as f64
            + if o.size == SizeClass::XS { 380. } else { 0. }
            + if o.state == UnitState::Stunned {
                75.
            } else {
                0.
            }
    };
    p.contacts
        .iter()
        .filter(|o| tick - o.tick <= 95 && o.state.blocks_vision())
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
}

fn search(p: &Picture, a: &Arena, tick: u32, from: Vec2) -> Vec2 {
    if let Some(hit) = p.hit_reports.last().filter(|h| tick - h.impact_tick <= 130) {
        return hit.launch_pos;
    }
    if let Some(r) = p.reveals.last().filter(|r| tick - r.tick <= 100) {
        return r.pos;
    }
    let centre = Vec2::new(a.width * 0.5, a.height * 0.5);
    if let Some(b) = p.broadcasts.last() {
        let cells: Vec<_> = b
            .teams
            .iter()
            .filter(|(t, _)| *t != TeamLabel(0))
            .flat_map(|(_, cs)| cs)
            .map(|c| c.centre(a.width, a.height))
            .collect();
        if let Some(&nearest) = cells
            .iter()
            .min_by(|x, y| x.dist(from).total_cmp(&y.dist(from)))
        {
            if nearest.dist(from) > 80. {
                return nearest;
            }
            return cells[((tick - b.tick) / 100) as usize % cells.len()];
        }
    }
    centre
}
