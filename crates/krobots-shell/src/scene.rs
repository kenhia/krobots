//! From a segment's ground truth to things to draw (WI 5575).
//!
//! [`marks`] reads a [`Segment`] and returns [`Mark`]s in field metres,
//! back to front; the window only converts them to screen shapes. Sizes say
//! whether they are metres (they scale with the view: bodies, blasts) or
//! screen points (they do not: state lights, shot lines, flashes), so the
//! lights stay readable when the view is pulled back.
//!
//! Every body is drawn at the unit's true collision radius and nothing
//! drawn for a unit extends past it except its screen-sized lights.

use crate::palette;
use crate::viewport::Viewport;
use eframe::egui::Color32;
use krobots_sim::geom::{Shape, Vec2};
use krobots_sim::life::Life;
use krobots_sim::scoring::show;
use krobots_sim::segment::{BeamOutcome, BeamShot, EndReason, Segment, UnitSummary};
use krobots_sim::unit::Emitter;
use std::f64::consts::TAU;

/// A beam is drawn for this many ticks, fading.
pub const BEAM_TICKS: u32 = 4;
/// A hit flash lasts this many ticks.
pub const FLASH_TICKS: u32 = 8;
/// A landed lob's blast shows for this many ticks.
pub const BLAST_TICKS: u32 = 10;

/// A size on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extent {
    /// Field metres: scales with the view.
    Metres(f64),
    /// Screen points: the same at every zoom.
    Points(f64),
    /// A state light: the larger of metres (so it sits inside the body
    /// when the view is close) and points (so it stays readable when the
    /// view is pulled back).
    Light(f64, f64),
}

impl Extent {
    /// Screen points on this view.
    #[expect(clippy::disallowed_methods, reason = "drawing only")]
    pub fn on(self, view: &Viewport) -> f64 {
        match self {
            Extent::Metres(m) => view.length(m),
            Extent::Points(p) => p,
            Extent::Light(m, p) => view.length(m).max(p),
        }
    }
}

/// A line's width and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub width: Extent,
    pub colour: Color32,
}

/// One thing to draw. Positions are field metres.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Disc {
        centre: [f64; 2],
        radius: Extent,
        fill: Color32,
        edge: Option<Pen>,
    },
    Ring {
        centre: [f64; 2],
        radius: Extent,
        pen: Pen,
    },
    Line {
        from: [f64; 2],
        to: [f64; 2],
        pen: Pen,
    },
    Polygon {
        points: Vec<[f64; 2]>,
        fill: Color32,
        edge: Pen,
    },
    /// Part of a circle, starting at `start` radians (screen angle, y
    /// down) and sweeping `sweep` radians clockwise on screen.
    Arc {
        centre: [f64; 2],
        radius: Extent,
        start: f64,
        sweep: f64,
        pen: Pen,
    },
    /// An X.
    Cross {
        centre: [f64; 2],
        half: Extent,
        pen: Pen,
    },
}

fn p(v: Vec2) -> [f64; 2] {
    [v.x, v.y]
}

fn pts(n: f64) -> Extent {
    Extent::Points(n)
}

fn pen(width: Extent, colour: Color32) -> Pen {
    Pen { width, colour }
}

/// The last tick played, if any.
pub fn last_played(s: &Segment) -> Option<u32> {
    s.tick().checked_sub(1)
}

/// Ticks since `tick`, if it is within `window` ticks of `now` (0 on the
/// tick itself).
fn age(now: u32, tick: u32, window: u32) -> Option<u32> {
    now.checked_sub(tick).filter(|a| *a < window)
}

/// 1 when fresh, falling linearly to near 0 over the window.
fn fade(age: u32, window: u32) -> f32 {
    1.0 - age as f32 / window as f32
}

/// Everything to draw, back to front.
pub fn marks(s: &Segment) -> Vec<Mark> {
    let mut out = Vec::new();
    ground(s, &mut out);
    blasts(s, &mut out);
    let units = s.units();
    for u in &units {
        body(s, u, &mut out);
    }
    beams(s, &mut out);
    lobs_in_flight(s, &mut out);
    flashes(s, &units, &mut out);
    for u in &units {
        lights(s, u, &mut out);
    }
    out
}

/// The field: its edge, gate areas, pads and obstacles.
fn ground(s: &Segment, out: &mut Vec<Mark>) {
    let field = s.field();
    let (w, h) = (field.width, field.height);
    out.push(Mark::Polygon {
        points: vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]],
        fill: Color32::TRANSPARENT,
        edge: pen(pts(1.0), palette::faded(palette::OBSTACLE_EDGE, 0.6)),
    });
    let used: Vec<u32> = s.teams().iter().map(|t| t.gate).collect();
    let pad_radius = s.rules().params.launch_pad_radius;
    for gate in &field.gates {
        let colour = if used.contains(&gate.number) {
            palette::team(gate.number)
        } else {
            palette::GROUND
        };
        let c = gate.area.corners();
        out.push(Mark::Polygon {
            points: c.iter().map(|v| p(*v)).collect(),
            fill: palette::faded(colour, 0.05),
            edge: pen(pts(1.0), palette::faded(colour, 0.35)),
        });
        for pad in &gate.pads {
            out.push(Mark::Ring {
                centre: p(*pad),
                radius: Extent::Metres(pad_radius),
                pen: pen(pts(1.0), palette::faded(palette::GROUND, 0.9)),
            });
        }
    }
    for pad in s.pads().iter().filter(|x| x.closed_after(s.tick())) {
        // A force field: something is behind it and nobody can see what.
        let colour = palette::team(pad.gate);
        let c = p(pad.disc.centre);
        let r = pad.disc.radius;
        out.push(Mark::Disc {
            centre: c,
            radius: Extent::Metres(r),
            fill: palette::faded(colour, 0.22),
            edge: Some(pen(pts(1.5), palette::faded(colour, 0.85))),
        });
        for k in [-0.5, 0.0, 0.5] {
            let y = c[1] + k * r;
            let half = (r * r - (k * r) * (k * r)).sqrt() * 0.9;
            out.push(Mark::Line {
                from: [c[0] - half, y],
                to: [c[0] + half, y],
                pen: pen(Extent::Metres(r * 0.08), palette::faded(colour, 0.5)),
            });
        }
    }
    for o in &field.obstacles {
        let edge = pen(pts(1.5), palette::OBSTACLE_EDGE);
        out.push(match &o.shape {
            Shape::Circle(c) => Mark::Disc {
                centre: p(c.centre),
                radius: Extent::Metres(c.radius),
                fill: palette::OBSTACLE_FILL,
                edge: Some(edge),
            },
            Shape::Polygon(poly) => Mark::Polygon {
                points: poly.vertices().iter().map(|v| p(*v)).collect(),
                fill: palette::OBSTACLE_FILL,
                edge,
            },
        });
    }
}

/// A unit's body: a disc at its true radius with a heading mark inside it.
fn body(s: &Segment, u: &UnitSummary, out: &mut Vec<Mark>) {
    let Some(spec) = s.unit_spec(u.gate, u.roster_index) else {
        return;
    };
    let r = spec.radius;
    let colour = palette::team(u.gate);
    let centre = p(u.pos);
    let tip = p(u.pos + Vec2::from_heading(u.heading) * (r * 0.92));
    match u.life {
        Life::Active => {
            out.push(Mark::Disc {
                centre,
                radius: Extent::Metres(r),
                fill: colour,
                edge: None,
            });
            out.push(Mark::Line {
                from: centre,
                to: tip,
                pen: pen(Extent::Metres(r * 0.2), palette::BACKGROUND),
            });
        }
        Life::Stunned { .. } => {
            out.push(Mark::Disc {
                centre,
                radius: Extent::Metres(r),
                fill: palette::faded(colour, 0.35),
                edge: None,
            });
            out.push(Mark::Line {
                from: centre,
                to: tip,
                pen: pen(
                    Extent::Metres(r * 0.2),
                    palette::faded(palette::BACKGROUND, 0.6),
                ),
            });
        }
        Life::Disabled { .. } => out.push(Mark::Ring {
            centre,
            radius: Extent::Metres(r * 0.9),
            pen: pen(Extent::Metres(r * 0.2), palette::faded(colour, 0.22)),
        }),
    }
}

/// The screen-sized state lights: protected, rebooting, disabled. An
/// active unit out of protection has none, as a vest with all lights
/// steady.
fn lights(s: &Segment, u: &UnitSummary, out: &mut Vec<Mark>) {
    let centre = p(u.pos);
    let r = s
        .unit_spec(u.gate, u.roster_index)
        .map_or(0.0, |x| x.radius);
    match u.life {
        Life::Active if u.protected => out.push(Mark::Disc {
            centre,
            radius: Extent::Light(r * 0.3, 2.0),
            fill: palette::FLASH,
            edge: None,
        }),
        Life::Active => {}
        Life::Stunned { since } => {
            let reboot = s
                .unit_spec(u.gate, u.roster_index)
                .map_or(1, |x| x.reboot_ticks.max(1));
            let done = reboot_progress(s.tick(), since, reboot);
            out.push(Mark::Arc {
                centre,
                radius: Extent::Light(r * 0.6, 5.0),
                start: -TAU / 4.0,
                sweep: TAU * done,
                pen: pen(Extent::Light(r * 0.15, 2.0), palette::REBOOT),
            });
            out.push(Mark::Disc {
                centre,
                radius: Extent::Light(r * 0.15, 1.5),
                fill: palette::REBOOT,
                edge: None,
            });
        }
        Life::Disabled { .. } => out.push(Mark::Cross {
            centre,
            half: Extent::Light(r * 0.45, 2.5),
            pen: pen(pts(1.2), palette::faded(palette::SECONDARY_TEXT, 0.55)),
        }),
    }
}

/// How far through its reboot a unit stunned on `since` is, 0 to 1, once
/// `played` ticks have been played.
#[expect(clippy::disallowed_methods, reason = "drawing only")]
pub fn reboot_progress(played: u32, since: u32, reboot_ticks: u32) -> f64 {
    (f64::from(played.saturating_sub(since)) / f64::from(reboot_ticks.max(1))).clamp(0.0, 1.0)
}

/// Where a beam ended: at what it met, or at its range if it met nothing.
pub fn beam_end(s: &Segment, b: &BeamShot) -> Vec2 {
    let distance = match b.outcome {
        BeamOutcome::Obstacle { distance }
        | BeamOutcome::Edge { distance }
        | BeamOutcome::Tie { distance }
        | BeamOutcome::Foul { distance, .. }
        | BeamOutcome::Miss { distance, .. }
        | BeamOutcome::Hit { distance, .. } => distance,
        BeamOutcome::Nothing => s
            .unit_spec(b.gate, b.roster_index)
            .and_then(|spec| spec.emitters.get(b.emitter))
            .map_or(0.0, |e| match e {
                Emitter::Beam(_, beam) => beam.range,
                Emitter::Lob(..) => 0.0,
            }),
    };
    b.from + Vec2::from_heading(b.heading) * distance
}

fn beams(s: &Segment, out: &mut Vec<Mark>) {
    let Some(now) = last_played(s) else { return };
    let shots = s.shots();
    let first = shots.partition_point(|b| b.tick + BEAM_TICKS <= now);
    for b in &shots[first..] {
        let Some(a) = age(now, b.tick, BEAM_TICKS) else {
            continue;
        };
        out.push(Mark::Line {
            from: p(b.from),
            to: p(beam_end(s, b)),
            pen: pen(
                pts(1.6),
                palette::faded(palette::shot(b.gate), fade(a, BEAM_TICKS)),
            ),
        });
    }
}

/// Where a lob is in its flight once `played` ticks have been played:
/// along the straight line from launch to impact.
#[expect(clippy::disallowed_methods, reason = "drawing only")]
pub fn lob_position(from: Vec2, impact: Vec2, launched: u32, lands_on: u32, played: u32) -> Vec2 {
    let flight = f64::from(lands_on.saturating_sub(launched).max(1));
    let t = (f64::from(played.saturating_sub(launched)) / flight).clamp(0.0, 1.0);
    from + (impact - from) * t
}

fn lobs_in_flight(s: &Segment, out: &mut Vec<Mark>) {
    for l in s.in_flight() {
        let colour = palette::shot(l.gate);
        out.push(Mark::Ring {
            centre: p(l.impact),
            radius: Extent::Metres(l.blast_radius),
            pen: pen(pts(1.0), palette::faded(colour, 0.35)),
        });
        out.push(Mark::Disc {
            centre: p(lob_position(l.from, l.impact, l.tick, l.lands_on, s.tick())),
            radius: Extent::Light(1.2, 3.5),
            fill: colour,
            edge: Some(pen(pts(1.0), palette::BACKGROUND)),
        });
    }
}

fn blasts(s: &Segment, out: &mut Vec<Mark>) {
    let Some(now) = last_played(s) else { return };
    for l in s.lobs() {
        let Some(a) = age(now, l.lands_on, BLAST_TICKS) else {
            continue;
        };
        let f = fade(a, BLAST_TICKS);
        let colour = palette::shot(l.gate);
        out.push(Mark::Disc {
            centre: p(l.impact),
            radius: Extent::Metres(l.blast_radius),
            fill: palette::faded(colour, 0.35 * f),
            edge: Some(pen(pts(1.5), palette::faded(colour, f))),
        });
    }
}

/// A flash on every valid hit: the target lit white, fading. It covers
/// the body when the view is close and is screen-sized when it is not.
fn flashes(s: &Segment, units: &[UnitSummary], out: &mut Vec<Mark>) {
    let Some(now) = last_played(s) else { return };
    let hits = s.hits();
    let first = hits.partition_point(|h| h.tick + FLASH_TICKS <= now);
    for h in hits[first..].iter().filter(|h| h.valid) {
        let Some(a) = age(now, h.tick, FLASH_TICKS) else {
            continue;
        };
        let Some(target) = units
            .iter()
            .find(|u| u.gate == h.target_gate && u.roster_index == h.target_roster_index)
        else {
            continue;
        };
        let r = s
            .unit_spec(target.gate, target.roster_index)
            .map_or(0.0, |x| x.radius);
        out.push(Mark::Disc {
            centre: p(target.pos),
            radius: Extent::Light(r * 0.9, 6.0),
            fill: palette::faded(palette::FLASH, 0.85 * fade(a, FLASH_TICKS)),
            edge: None,
        });
    }
}

/// A firing unit further than this from its target, metres, is left out
/// of a fight's frame (a lob can come from far away).
pub const FIGHT_REACH: f64 = 160.0;

/// The latest fight at or before the last tick played, as two points to
/// frame: where the firing unit is now, if within [`FIGHT_REACH`], and
/// where its target is now (a unit's position, or the point a beam met). The latest of the last
/// valid hit and the last beam that met an enemy wins; failing both, the
/// last beam fired.
#[expect(clippy::disallowed_methods, reason = "drawing only")]
pub fn latest_fight(s: &Segment) -> Option<([f64; 2], [f64; 2])> {
    let units = s.units();
    let at = |gate: u32, roster_index: usize| {
        units
            .iter()
            .find(|u| u.gate == gate && u.roster_index == roster_index)
            .map(|u| p(u.pos))
    };
    let near = |firer: [f64; 2], target: [f64; 2]| {
        let d = ((firer[0] - target[0]).powi(2) + (firer[1] - target[1]).powi(2)).sqrt();
        if d <= FIGHT_REACH {
            firer
        } else {
            target
        }
    };
    let hit = s.hits().iter().rev().filter(|h| h.valid).find_map(|h| {
        let target = at(h.target_gate, h.target_roster_index)?;
        let firer = at(h.firer_gate, h.firer_roster_index).unwrap_or(p(h.launch_pos));
        Some((h.tick, near(firer, target), target))
    });
    let met = |b: &&BeamShot| {
        matches!(
            b.outcome,
            BeamOutcome::Hit { .. } | BeamOutcome::Miss { .. }
        )
    };
    let beam = s.shots().iter().rev().find(met).map(|b| {
        let firer = at(b.gate, b.roster_index).unwrap_or(p(b.from));
        let end = p(beam_end(s, b));
        (b.tick, near(firer, end), end)
    });
    let latest = match (hit, beam) {
        (Some(h), Some(b)) => Some(if b.0 > h.0 { b } else { h }),
        (h, b) => h.or(b),
    };
    latest
        .map(|(_, a, b)| (a, b))
        .or_else(|| s.shots().last().map(|b| (p(b.from), p(beam_end(s, b)))))
}

/// One team's line in the overlay.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamLine {
    pub gate: u32,
    pub colour: Color32,
    pub roster: String,
    pub program: String,
    /// The running raw score, to one decimal place.
    pub raw: String,
    pub active: usize,
    pub stunned: usize,
    pub disabled: usize,
    pub waiting: usize,
}

/// Every team's line, by gate.
pub fn team_lines(s: &Segment) -> Vec<TeamLine> {
    let scores = s.scores();
    let units = s.units();
    s.teams()
        .into_iter()
        .map(|t| {
            let mine = || units.iter().filter(|u| u.gate == t.gate);
            let count = |f: fn(&Life) -> bool| mine().filter(|u| f(&u.life)).count();
            TeamLine {
                gate: t.gate,
                colour: palette::team(t.gate),
                roster: t.roster.clone(),
                program: t
                    .program
                    .clone()
                    .unwrap_or_else(|| "(unidentified)".to_string()),
                raw: scores
                    .iter()
                    .find(|x| x.gate == t.gate)
                    .map_or_else(|| "0.0".to_string(), |x| show(&x.raw(), 1)),
                active: count(|l| matches!(l, Life::Active)),
                stunned: count(|l| matches!(l, Life::Stunned { .. })),
                disabled: count(|l| matches!(l, Life::Disabled { .. })),
                waiting: t.roster_units - t.deployed,
            }
        })
        .collect()
}

/// How the segment ended, once it has, in a line.
pub fn ending_line(s: &Segment) -> Option<String> {
    let e = s.ending()?;
    let how = match e.reason {
        EndReason::TickLimit => format!("tick limit reached after tick {}", e.last_tick),
        EndReason::FiringClosed => format!("firing closed; ended after tick {}", e.last_tick),
    };
    let bonus = match &e.bonus {
        Some((gate, amount)) => format!(", last team standing: gate {gate} (+{})", show(amount, 1)),
        None => String::new(),
    };
    let scored = match krobots_run::Status::of(s) {
        krobots_run::Status::Diagnostic => " (diagnostic: no official result)",
        krobots_run::Status::Official | krobots_run::Status::Unfinished => "",
        _ => " (unscored)",
    };
    Some(format!("Segment over: {how}{bonus}{scored}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_run::{setup, Match, Shuffle};
    use krobots_sim::reference;
    use krobots_teams::Program;

    fn segment(seed: u64) -> Segment {
        let roster = |name: &str| {
            reference::rosters()
                .into_iter()
                .find(|r| r.name == name)
                .unwrap()
        };
        let m = Match {
            seed,
            teams: vec![(1, 1, roster("Balanced")), (2, 2, roster("Scout net"))],
            hits: Vec::new(),
            hold_fire: false,
            programs: vec![Program::Wanderer, Program::Hunter],
            ticks: None,
            diagnostic: false,
        };
        setup(&m, Shuffle::default()).unwrap()
    }

    fn played(seed: u64, ticks: u32) -> Segment {
        let mut s = segment(seed);
        while s.tick() < ticks && !s.finished() {
            s.step();
        }
        s
    }

    /// Ruleset v12 §3.1 [council]: a diagnostic segment produces no
    /// official result, and the window says so when it ends; a competitive
    /// one ends unlabelled. Catches: the label taken from the rosters.
    #[test]
    fn a_diagnostic_ending_is_labelled() {
        for (diagnostic, gate1, suffix) in [
            (true, "Balanced", " (diagnostic: no official result)"),
            (true, "Unarmed wall", " (diagnostic: no official result)"),
            (false, "Balanced", ""),
        ] {
            let roster = |name: &str| {
                reference::rosters()
                    .into_iter()
                    .find(|r| r.name == name)
                    .unwrap()
            };
            let m = Match {
                seed: 3,
                teams: vec![(1, 1, roster(gate1)), (2, 2, roster("Scout net"))],
                hits: Vec::new(),
                hold_fire: false,
                programs: vec![Program::Wanderer, Program::Hunter],
                ticks: Some(3),
                diagnostic,
            };
            let mut s = setup(&m, Shuffle::default()).unwrap();
            assert_eq!(ending_line(&s), None);
            while !s.finished() {
                s.step();
            }
            let line = ending_line(&s).unwrap();
            assert!(line.ends_with(suffix), "{line}");
            assert_eq!(line.contains("diagnostic"), diagnostic, "{line}");
            assert!(!line.contains("unscored"), "{line}");
        }
    }

    #[test]
    fn extents_follow_the_view_or_hold_their_size() {
        let mut v = Viewport::fit(
            [1400.0, 900.0],
            crate::viewport::Canvas::new([0.0, 0.0], [1600.0, 900.0]),
        );
        v.scale = 2.0;
        assert_eq!(Extent::Metres(3.0).on(&v), 6.0);
        assert_eq!(Extent::Points(3.0).on(&v), 3.0);
        assert_eq!(Extent::Light(1.0, 5.0).on(&v), 5.0);
        v.scale = 20.0;
        assert_eq!(Extent::Light(1.0, 5.0).on(&v), 20.0);
    }

    #[test]
    fn small_helpers() {
        assert_eq!(age(10, 10, 4), Some(0));
        assert_eq!(age(10, 7, 4), Some(3));
        assert_eq!(age(10, 6, 4), None);
        assert_eq!(age(5, 6, 4), None);
        assert_eq!(fade(0, 4), 1.0);
        assert_eq!(reboot_progress(15, 10, 20), 0.25);
        assert_eq!(reboot_progress(99, 10, 20), 1.0);
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(100.0, 50.0);
        assert_eq!(lob_position(a, b, 10, 20, 15), Vec2::new(50.0, 25.0));
        assert_eq!(lob_position(a, b, 10, 20, 30), b);
        assert_eq!(lob_position(a, b, 10, 20, 5), a);
    }

    #[test]
    fn before_any_tick_the_field_and_closed_pads_are_drawn() {
        let s = segment(7);
        let marks = marks(&s);
        let field = s.field();
        // Edge, gates, every gate pad, 34 closed pads with three hatch lines,
        // and every obstacle. No units, no combat.
        let pads: usize = field.gates.iter().map(|g| g.pads.len()).sum();
        assert_eq!(
            marks.len(),
            1 + field.gates.len() + pads + 34 * 4 + field.obstacles.len()
        );
        assert!(last_played(&s).is_none());
        assert!(team_lines(&s)
            .iter()
            .all(|t| t.active == 0 && t.waiting > 0));
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "drawing only")]
    fn every_body_is_at_its_true_radius_and_its_mark_stays_inside() {
        let s = played(20261219, 400);
        let marks = marks(&s);
        // Since sprint 007 a scout without a coach order stays at its pad,
        // centred on it, so a pad's own outline shares the scout's centre:
        // it is the field's mark, not the body's.
        // Identified by everything the field draws it with (A7): a gate
        // pad's centre, the pad radius and the pad pen.
        let pad_radius = s.rules().params.launch_pad_radius;
        let pad_pen = pen(pts(1.0), palette::faded(palette::GROUND, 0.9));
        let pad_centres: Vec<[f64; 2]> = s
            .field()
            .gates
            .iter()
            .flat_map(|g| g.pads.iter().map(|q| p(*q)))
            .collect();
        let pad_outline = |m: &Mark| {
            matches!(m, Mark::Ring { centre, radius: Extent::Metres(x), pen }
                if *x == pad_radius && *pen == pad_pen && pad_centres.contains(centre))
        };
        for u in s.units() {
            let r = s.unit_spec(u.gate, u.roster_index).unwrap().radius;
            let c = [u.pos.x, u.pos.y];
            let mine: Vec<&Mark> = marks
                .iter()
                .filter(|m| !pad_outline(m))
                .filter(|m| match m {
                    Mark::Disc { centre, .. }
                    | Mark::Ring { centre, .. }
                    | Mark::Arc { centre, .. }
                    | Mark::Cross { centre, .. } => *centre == c,
                    Mark::Line { from, .. } => *from == c,
                    Mark::Polygon { .. } => false,
                })
                .collect();
            assert!(!mine.is_empty());
            for m in mine {
                match m {
                    Mark::Disc {
                        radius: Extent::Metres(x),
                        ..
                    }
                    | Mark::Ring {
                        radius: Extent::Metres(x),
                        ..
                    } => assert!(*x <= r + 1e-9, "a body larger than its footprint"),
                    Mark::Line { from, to, .. } => {
                        let d = ((to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2)).sqrt();
                        assert!(d < r, "a heading mark past the footprint");
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn state_is_visible_in_the_marks() {
        // Find a tick with a stunned and a disabled unit.
        let mut s = segment(20261219);
        let mut seen = (false, false, false);
        while !s.finished() && !(seen.0 && seen.1 && seen.2) {
            s.step();
            let units = s.units();
            let marks = marks(&s);
            for u in &units {
                let c = [u.pos.x, u.pos.y];
                match u.life {
                    Life::Stunned { .. } => {
                        seen.0 = true;
                        assert!(marks.iter().any(|m| matches!(m,
                            Mark::Arc { centre, pen, .. } if *centre == c && pen.colour == palette::REBOOT)));
                    }
                    Life::Disabled { .. } => {
                        seen.1 = true;
                        assert!(marks
                            .iter()
                            .any(|m| matches!(m, Mark::Cross { centre, .. } if *centre == c)));
                    }
                    Life::Active if u.protected => {
                        seen.2 = true;
                        assert!(marks.iter().any(|m| matches!(m,
                            Mark::Disc { centre, fill, radius: Extent::Light(..), .. }
                                if *centre == c && *fill == palette::FLASH)));
                    }
                    Life::Active => {}
                }
            }
        }
        assert!(seen.0 && seen.1 && seen.2, "{seen:?}");
    }

    #[test]
    fn beams_end_where_they_ended_and_fade() {
        let mut s = segment(20261219);
        while s.shots().is_empty() {
            s.step();
        }
        let b = *s.shots().last().unwrap();
        let end = beam_end(&s, &b);
        let lines = |s: &Segment| {
            marks(s)
                .into_iter()
                .filter_map(|m| match m {
                    Mark::Line { from, to, pen } if pen.width == Extent::Points(1.6) => {
                        Some((from, to, pen.colour))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let now = lines(&s);
        let drawn = now
            .iter()
            .find(|l| l.0 == [b.from.x, b.from.y])
            .expect("the beam is drawn");
        assert_eq!(drawn.1, [end.x, end.y]);
        assert_eq!(drawn.2.a(), 255);
        let reach = b.from.dist(end);
        let range = match s.unit_spec(b.gate, b.roster_index).unwrap().emitters[b.emitter] {
            Emitter::Beam(_, beam) => beam.range,
            Emitter::Lob(..) => unreachable!(),
        };
        assert!(reach <= range + 1e-9);
        for _ in 0..BEAM_TICKS {
            s.step();
        }
        assert!(!lines(&s)
            .iter()
            .any(|l| l.0 == [b.from.x, b.from.y] && l.1 == [end.x, end.y]));
    }

    #[test]
    fn lobs_fly_and_land() {
        let mut s = segment(20261219);
        while s.in_flight().is_empty() && !s.finished() {
            s.step();
        }
        let l = s.in_flight()[0];
        assert!(marks(&s).iter().any(|m| matches!(m,
            Mark::Ring { centre, radius: Extent::Metres(r), .. }
                if *centre == [l.impact.x, l.impact.y] && *r == l.blast_radius)));
        while s.tick() <= l.lands_on {
            s.step();
        }
        assert!(marks(&s).iter().any(|m| matches!(m,
            Mark::Disc { centre, radius: Extent::Metres(r), .. }
                if *centre == [l.impact.x, l.impact.y] && *r == l.blast_radius)));
    }

    #[test]
    fn a_valid_hit_flashes_and_frames_a_fight() {
        // The first seed whose first valid hit is a lob whose firer is now
        // further than FIGHT_REACH from its target (as `latest_fight`
        // measures it), so its target alone is framed. A fixed seed (7, then
        // 20261219) went stale each time the test teams' play changed
        // (sprint 006's coach, sprint 007's fixed scout controller); the
        // search keeps the property, not the seed.
        let (s, target) = (1..=40)
            .find_map(|seed| {
                let mut s = segment(seed);
                while !s.finished() && !s.hits().iter().any(|h| h.valid) {
                    s.step();
                }
                let h = *s.hits().iter().rev().find(|h| h.valid)?;
                let units = s.units();
                let target = *units
                    .iter()
                    .find(|u| u.gate == h.target_gate && u.roster_index == h.target_roster_index)
                    .unwrap();
                let firer = units
                    .iter()
                    .find(|u| u.gate == h.firer_gate && u.roster_index == h.firer_roster_index)
                    .map_or(h.launch_pos, |u| u.pos);
                (h.weapon == krobots_sim::segment::Weapon::Lob
                    && firer.dist(target.pos) > FIGHT_REACH)
                    .then_some((s, target))
            })
            .expect("a seed whose first valid hit is a long lob");
        assert!(marks(&s).iter().any(|m| matches!(m,
            Mark::Disc { fill, radius: Extent::Light(..), .. }
                if *fill == palette::faded(palette::FLASH, 0.85))));
        let (a, b) = latest_fight(&s).unwrap();
        assert_eq!(b, [target.pos.x, target.pos.y]);
        assert_eq!(a, b);
    }

    #[test]
    fn the_overlay_counts_every_unit_and_names_the_ending() {
        let s = played(7, 7000);
        let lines = team_lines(&s);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].roster, "Balanced");
        let units = s.units();
        for t in &lines {
            let deployed = units.iter().filter(|u| u.gate == t.gate).count();
            assert_eq!(t.active + t.stunned + t.disabled, deployed);
        }
        assert_eq!(
            lines[0].active + lines[0].stunned + lines[0].disabled + lines[0].waiting,
            11
        );
        let raw: Vec<String> = s.scores().iter().map(|x| show(&x.raw(), 1)).collect();
        assert_eq!(lines.iter().map(|t| t.raw.clone()).collect::<Vec<_>>(), raw);
        assert!(ending_line(&s).unwrap().starts_with("Segment over"));
        assert!(ending_line(&segment(7)).is_none());
    }
}
