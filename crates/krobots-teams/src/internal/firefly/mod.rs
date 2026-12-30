//! Firefly. The coach spreads a net, the pack closes and a single
//! travelling mortar looks for a finish. See README.md for the entry.

mod coach;
mod pilot;
mod weapons;

use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::maths;
use krobots_api::program::{Arena, Coach, CoachSetup, Controller, TeamProgram, UnitSetup};
use krobots_api::sensing::{Observation, Picture, UnitState};
use krobots_api::unit::{Emitter, UnitSpec};

pub struct Firefly;

impl TeamProgram for Firefly {
    fn name(&self) -> &str {
        "firefly"
    }
    fn version(&self) -> &str {
        "2"
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(coach::Conductor))
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(pilot::Pilot::default())
    }
}

fn direction(v: Vec2) -> Vec2 {
    v * (1.0 / maths::max(v.len(), 0.001))
}

fn across(v: Vec2) -> Vec2 {
    Vec2::new(-v.y, v.x)
}

fn inside(arena: &Arena, p: Vec2) -> Vec2 {
    Vec2::new(
        maths::clamp(p.x, 0., arena.width),
        maths::clamp(p.y, 0., arena.height),
    )
}

fn mortar(spec: &UnitSpec) -> bool {
    matches!(spec.emitters.first(), Some(Emitter::Lob(..)))
}

// Rank only the team's observations. Never turn a stale label into a
// current position. The contact ID breaks ties even on identical bearings.
fn quarry(picture: &Picture, tick: u32, from: Vec2) -> Option<&Observation> {
    picture
        .contacts
        .iter()
        .filter(|c| c.state.senses() && tick - c.tick <= 100 && c.size != SizeClass::XS)
        .min_by_key(|c| {
            (
                ((from.dist(c.pos) + 2. * f64::from(tick - c.tick)) * 10.) as u32,
                c.contact,
            )
        })
}

fn search(picture: &Picture, tick: u32, arena: &Arena, from: Vec2) -> Vec2 {
    let centre = Vec2::new(arena.width, arena.height) * 0.5;
    if let Some(r) = picture
        .hit_reports
        .last()
        .filter(|r| tick - r.launch_tick < 130)
    {
        return r.launch_pos;
    }
    if let Some(r) = picture.reveals.last().filter(|r| tick - r.tick < 80) {
        return r.pos;
    }
    if let Some(p) = picture.broadcasts.last().and_then(|b| {
        b.teams
            .iter()
            .filter(|(label, _)| label.0 != 0)
            .flat_map(|(_, cells)| cells)
            .map(|cell| cell.centre(arena.width, arena.height))
            .min_by(|a, b| {
                from.dist(*a)
                    .total_cmp(&from.dist(*b))
                    .then(a.x.total_cmp(&b.x))
                    .then(a.y.total_cmp(&b.y))
            })
    }) {
        return p;
    }
    if let Some(c) = picture
        .contacts
        .iter()
        .filter(|c| c.state == UnitState::Stunned && tick - c.tick < 100)
        .max_by_key(|c| (c.tick, c.contact))
    {
        return c.pos;
    }
    let forward = Vec2::from_heading(arena.inward);
    centre
        + forward * (arena.width * 0.23)
        + across(forward) * (arena.height * 0.23 * maths::sin(f64::from(tick) * 0.008))
}
