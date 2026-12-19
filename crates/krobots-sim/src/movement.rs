//! Movement, collision and energy (ref-5 §5, ruleset v7 §10.2).
//!
//! Each tick every unit that can move gets a command: a target speed and a
//! turn. [`resolve_movement`] applies ref-5 §5's five steps to all of them
//! together:
//!
//! 1. clamp the target speed to `[−vmax ÷ 2, vmax]` and the turn to the
//!    turn rate;
//! 2. turn, then move the speed toward the target by at most `vmax ÷ 15`;
//! 3. if the unit cannot pay for that speed, cut it to what it can pay for,
//!    keeping the sign (this overrides the braking limit);
//! 4. sweep every unit along its new heading at once, stopping each one at
//!    its first contact with the field edge, an obstacle, a closed launch
//!    pad or a blocking unit, and charge for the distance actually
//!    travelled;
//! 5. the velocity after this is the one beam accuracy uses.
//!
//! Collisions are resolved without team or array order: the engine finds the
//! earliest contact in the tick, stops every unit taking part in any contact
//! at that moment, and continues with the rest. Each round stops at least
//! one unit, so a tick takes at most one round per unit plus one.

use crate::geom::{Circle, ConvexPolygon, Shape, Vec2};
use crate::unit::UnitSpec;
use std::f64::consts::{PI, TAU};

/// How close counts as touching, metres. A numerical convention of this
/// build, not a rule: positions that should be exactly in contact can end a
/// few ulps apart, and a unit that close is treated as touching (so it may
/// move away or along, and is stopped if it moves in).
pub const CONTACT_EPSILON: f64 = 1e-9;

/// A touching unit whose motion toward the surface it touches is no more
/// than this, metres per tick, is moving along it, not into it. A numerical
/// convention: a heading's direction vector is rounded (`cos π/2` is 6e-17,
/// not 0), so a unit driving exactly along a wall would otherwise be stopped
/// by rounding. The most a unit can sink into a surface this way is this
/// figure per tick, 6e-9 m over a 6000-tick segment.
pub const TANGENT_EPSILON: f64 = 1e-12;

/// Contacts whose times differ by no more than this fraction of a tick are
/// "simultaneous" and resolved together. A numerical convention: two
/// contacts that are simultaneous in exact arithmetic can be computed a few
/// ulps apart.
pub const TIME_EPSILON: f64 = 1e-12;

/// A movement command (ref-5 §5, §6 "one movement command").
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct MoveCommand {
    /// Target speed, m/tick; negative for reverse.
    pub target_speed: f64,
    /// Turn this tick, radians; positive is anticlockwise on screen.
    pub turn: f64,
}

/// The movement figures of one unit (from [`UnitSpec`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mobility {
    /// Top speed `vmax`.
    pub top_speed: f64,
    /// Acceleration and braking per tick.
    pub acceleration: f64,
    /// Fastest reverse, positive.
    pub reverse_speed: f64,
    /// Turn rate, rad/tick.
    pub turn_rate: f64,
    /// Energy per metre travelled.
    pub energy_per_metre: f64,
}

impl Mobility {
    /// A unit's mobility.
    pub fn of(spec: &UnitSpec) -> Self {
        Self {
            top_speed: spec.top_speed,
            acceleration: spec.acceleration,
            reverse_speed: spec.reverse_speed,
            turn_rate: spec.turn_rate,
            energy_per_metre: spec.energy_per_metre,
        }
    }
}

/// One unit on the field as movement sees it: active (protected or not) or
/// stunned. Disabled units and units still waiting to deploy are not
/// bodies; a waiting unit's closed launch pad is an obstacle instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// Centre.
    pub pos: Vec2,
    /// Heading, radians, kept in `[−π, π)`.
    pub heading: f64,
    /// Current speed, m/tick (negative in reverse).
    pub speed: f64,
    /// Energy in store.
    pub energy: f64,
    /// Footprint radius.
    pub radius: f64,
    /// Movement figures.
    pub mobility: Mobility,
    /// Velocity after the last movement step (ref-5 §5 step 5).
    pub velocity: Vec2,
}

/// Everything a body can hit that is not another body.
#[derive(Clone, Debug, Default)]
pub struct Surroundings<'a> {
    /// Field width.
    pub width: f64,
    /// Field height.
    pub height: f64,
    /// Static obstacles.
    pub obstacles: Vec<&'a Shape>,
    /// Closed launch pads (ref-5 §2.1: they block movement like obstacles).
    pub closed_pads: Vec<Circle>,
}

impl<'a> Surroundings<'a> {
    /// A field's edge and static obstacles, plus the launch pads still
    /// closed this tick.
    pub fn of(field: &'a crate::field::Field, closed_pads: Vec<Circle>) -> Self {
        Self {
            width: field.width,
            height: field.height,
            obstacles: field.obstacles.iter().map(|o| &o.shape).collect(),
            closed_pads,
        }
    }
}

/// What stopped a body this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The field edge.
    Edge,
    /// A static obstacle, by its index in [`Surroundings::obstacles`].
    Obstacle(usize),
    /// A closed launch pad, by its index in [`Surroundings::closed_pads`].
    Pad(usize),
    /// Another body, by its index.
    Body(usize),
}

/// What happened to one body in a movement step.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveOutcome {
    /// Metres travelled.
    pub distance: f64,
    /// Energy charged.
    pub energy_spent: f64,
    /// The contact that stopped it, if one did. With several simultaneous
    /// contacts, the first in a fixed order (edge, obstacles, pads, bodies
    /// by index) is reported; all of them stop it.
    pub stopped_by: Option<Stop>,
}

/// Wraps a heading into `[−π, π)`.
pub fn wrap_heading(h: f64) -> f64 {
    (h + PI).rem_euclid(TAU) - PI
}

/// Recharges energy for one tick, never above capacity (ref-5 §4.3).
pub fn recharge(energy: f64, capacity: f64, rate: f64) -> f64 {
    (energy + rate).min(capacity)
}

/// Steps 1 to 3 for one body: the heading and speed it will sweep with.
pub fn plan(body: &Body, cmd: MoveCommand) -> (f64, f64) {
    let m = &body.mobility;
    // Step 1: clamp.
    let target = cmd.target_speed.clamp(-m.reverse_speed, m.top_speed);
    let turn = cmd.turn.clamp(-m.turn_rate, m.turn_rate);
    // Step 2: turn, then accelerate or brake by at most the acceleration.
    let heading = wrap_heading(body.heading + turn);
    let delta = (target - body.speed).clamp(-m.acceleration, m.acceleration);
    let mut speed = body.speed + delta;
    // Step 3: what the unit can pay for this tick overrides braking.
    if m.energy_per_metre > 0.0 {
        let affordable = body.energy / m.energy_per_metre;
        if speed.abs() > affordable {
            speed = affordable.copysign(speed);
        }
    }
    (heading, speed)
}

/// Resolves one movement step for every body together. `commands[i]` is
/// body `i`'s command; `None` means the body does not move this tick (a
/// stunned unit), though it still blocks. Returns one outcome per body.
pub fn resolve_movement(
    env: &Surroundings,
    bodies: &mut [Body],
    commands: &[Option<MoveCommand>],
) -> Vec<MoveOutcome> {
    assert_eq!(bodies.len(), commands.len(), "one command slot per body");
    let n = bodies.len();
    let mut disp = vec![Vec2::default(); n];
    let mut moving = vec![false; n];
    for i in 0..n {
        if let Some(cmd) = commands[i] {
            let (heading, speed) = plan(&bodies[i], cmd);
            bodies[i].heading = heading;
            bodies[i].speed = speed;
            disp[i] = Vec2::from_heading(heading) * speed;
            moving[i] = speed != 0.0;
        } else {
            bodies[i].speed = 0.0;
        }
    }
    let start: Vec<Vec2> = bodies.iter().map(|b| b.pos).collect();
    let mut stopped_by: Vec<Option<Stop>> = vec![None; n];
    // How much of the tick each body moved for.
    let mut moved_for = vec![0.0f64; n];
    let mut now = 0.0f64;

    loop {
        let remaining = 1.0 - now;
        if remaining <= 0.0 || !moving.iter().any(|&m| m) {
            break;
        }
        // Every contact within the rest of the tick: (time, body, stop).
        let mut contacts: Vec<(f64, usize, Stop)> = Vec::new();
        for i in (0..n).filter(|&i| moving[i]) {
            let b = &bodies[i];
            if let Some(t) = edge_contact(env, b.pos, disp[i], b.radius) {
                contacts.push((t, i, Stop::Edge));
            }
            for (k, shape) in env.obstacles.iter().enumerate() {
                if let Some(t) = shape_contact(shape, b.pos, disp[i], b.radius) {
                    contacts.push((t, i, Stop::Obstacle(k)));
                }
            }
            for (k, pad) in env.closed_pads.iter().enumerate() {
                let r = b.radius + pad.radius;
                if let Some(t) = pair_contact(b.pos, disp[i], pad.centre, Vec2::default(), r) {
                    contacts.push((t, i, Stop::Pad(k)));
                }
            }
        }
        for i in 0..n {
            for j in i + 1..n {
                if !(moving[i] || moving[j]) {
                    continue;
                }
                let r = bodies[i].radius + bodies[j].radius;
                let (pi, pj) = (bodies[i].pos, bodies[j].pos);
                let (di, dj) = (eff(&disp, &moving, i), eff(&disp, &moving, j));
                if let Some(t) = pair_contact(pi, di, pj, dj, r) {
                    contacts.push((t, i, Stop::Body(j)));
                    contacts.push((t, j, Stop::Body(i)));
                }
            }
        }
        contacts.retain(|c| c.0 <= remaining);
        let Some(tmin) = contacts.iter().map(|c| c.0).reduce(f64::min) else {
            advance(bodies, &disp, &moving, remaining);
            for i in (0..n).filter(|&i| moving[i]) {
                moved_for[i] += remaining;
            }
            break;
        };
        advance(bodies, &disp, &moving, tmin);
        for i in (0..n).filter(|&i| moving[i]) {
            moved_for[i] += tmin;
        }
        // Stop every body in any contact at this moment, together.
        let mut stops: Vec<(usize, Stop)> = contacts
            .iter()
            .filter(|c| c.0 <= tmin + TIME_EPSILON)
            .map(|c| (c.1, c.2))
            .collect();
        stops.sort_by_key(|&(i, s)| (i, stop_rank(s)));
        for (i, s) in stops {
            if stopped_by[i].is_none() && (moving[i] || matches!(s, Stop::Body(_))) {
                if moving[i] {
                    stopped_by[i] = Some(s);
                }
                moving[i] = false;
                bodies[i].speed = 0.0;
            }
        }
        now += tmin;
    }

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let distance = disp[i].len() * moved_for[i];
        let b = &mut bodies[i];
        let spent = b.mobility.energy_per_metre * distance;
        b.energy = (b.energy - spent).max(0.0);
        b.velocity = Vec2::from_heading(b.heading) * b.speed;
        // A body that moved the whole tick unobstructed has travelled exactly
        // its displacement; use it so no rounding creeps into the position.
        if stopped_by[i].is_none() && moved_for[i] == 1.0 {
            b.pos = start[i] + disp[i];
        }
        out.push(MoveOutcome {
            distance,
            energy_spent: spent,
            stopped_by: stopped_by[i],
        });
    }
    out
}

fn eff(disp: &[Vec2], moving: &[bool], i: usize) -> Vec2 {
    if moving[i] {
        disp[i]
    } else {
        Vec2::default()
    }
}

fn stop_rank(s: Stop) -> (u8, usize) {
    match s {
        Stop::Edge => (0, 0),
        Stop::Obstacle(k) => (1, k),
        Stop::Pad(k) => (2, k),
        Stop::Body(k) => (3, k),
    }
}

fn advance(bodies: &mut [Body], disp: &[Vec2], moving: &[bool], t: f64) {
    for (i, b) in bodies.iter_mut().enumerate() {
        if moving[i] {
            b.pos = b.pos + disp[i] * t;
        }
    }
}

/// Earliest time in `[0, ∞)` (fractions of the step) at which a disc at
/// `p`, radius `r`, moving by `d` per step, meets the field edge while
/// moving outward. `Some(0)` when it is already touching and moving out.
fn edge_contact(env: &Surroundings, p: Vec2, d: Vec2, r: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    let mut consider = |pos: f64, vel: f64, lo: f64, hi: f64| {
        let t = if pos >= hi - CONTACT_EPSILON {
            if vel <= TANGENT_EPSILON {
                return;
            }
            0.0
        } else if pos <= lo + CONTACT_EPSILON {
            if vel >= -TANGENT_EPSILON {
                return;
            }
            0.0
        } else if vel > 0.0 {
            (hi - pos) / vel
        } else if vel < 0.0 {
            (lo - pos) / vel
        } else {
            return;
        };
        best = Some(best.map_or(t, |b: f64| b.min(t)));
    };
    consider(p.x, d.x, r, env.width - r);
    consider(p.y, d.y, r, env.height - r);
    best
}

/// Earliest contact time of two discs moving linearly: centres `pi`, `pj`,
/// displacements `di`, `dj` per step, touching distance `r`. `Some(0)` when
/// they already touch and are moving into each other; `None` when they
/// never come into contact moving inward (touching discs moving apart or
/// along each other are not a contact). Symmetric in `i` and `j`.
pub fn pair_contact(pi: Vec2, di: Vec2, pj: Vec2, dj: Vec2, r: f64) -> Option<f64> {
    let dp = pj - pi;
    let dv = dj - di;
    let b = dp.dot(dv);
    let gap = dp.len();
    if gap - r <= CONTACT_EPSILON {
        // Closing speed along the line of centres.
        let closing = if gap > 0.0 { -b / gap } else { dv.len() };
        return (closing > TANGENT_EPSILON).then_some(0.0);
    }
    let a = dv.dot(dv);
    if a == 0.0 || b >= 0.0 {
        return None;
    }
    let c = dp.dot(dp) - r * r;
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    Some((-b - disc.sqrt()) / a)
}

/// Earliest contact time of a moving disc with a static shape.
fn shape_contact(shape: &Shape, p: Vec2, d: Vec2, r: f64) -> Option<f64> {
    match shape {
        Shape::Circle(c) => pair_contact(p, d, c.centre, Vec2::default(), r + c.radius),
        Shape::Polygon(poly) => polygon_contact(poly, p, d, r),
    }
}

/// Earliest time a disc of radius `r` at `p` moving by `d` touches a convex
/// polygon while moving into it: the moving centre's first entry into the
/// polygon grown by `r` (each edge pushed out by `r`, each vertex a disc of
/// radius `r`).
fn polygon_contact(poly: &ConvexPolygon, p: Vec2, d: Vec2, r: f64) -> Option<f64> {
    if d.x == 0.0 && d.y == 0.0 {
        return None;
    }
    if poly.dist_to_point(p) - r <= CONTACT_EPSILON {
        // Touching already: a contact only if moving inward.
        let q = poly.closest_boundary_point(p);
        let outward = if poly.contains(p) { q - p } else { p - q };
        let len = outward.len();
        let inward_speed = if len > 0.0 {
            -d.dot(outward) / len
        } else {
            d.len()
        };
        return (inward_speed > TANGENT_EPSILON).then_some(0.0);
    }
    let mut best: Option<f64> = None;
    let mut take = |t: f64| {
        if t >= 0.0 {
            best = Some(best.map_or(t, |b: f64| b.min(t)));
        }
    };
    for (a, b) in poly.edges() {
        let e = b - a;
        let len = e.len();
        let n = Vec2::new(e.y, -e.x) * (1.0 / len); // outward for positive winding
        let dn = d.dot(n);
        let h = (p - a).dot(n);
        if dn < 0.0 && h > r {
            let t = (r - h) / dn;
            let s = ((p + d * t) - a).dot(e) / len;
            if (0.0..=len).contains(&s) {
                take(t);
            }
        }
    }
    for &v in poly.vertices() {
        if let Some(t) = pair_contact(p, d, v, Vec2::default(), r) {
            take(t);
        }
    }
    best
}

/// Sets a body's speed to zero, as entering stun or becoming disabled does
/// (ref-5 §5). The state hook sprint 002's stun will call.
pub fn halt(body: &mut Body) {
    body.speed = 0.0;
    body.velocity = Vec2::default();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Rect;
    use crate::reference;
    use crate::unit::Rules;

    fn mob(spec: &UnitSpec) -> Mobility {
        Mobility::of(spec)
    }

    fn body_of(spec: &UnitSpec, x: f64, y: f64, heading: f64) -> Body {
        Body {
            pos: Vec2::new(x, y),
            heading,
            speed: 0.0,
            energy: spec.energy_capacity,
            radius: spec.radius,
            mobility: mob(spec),
            velocity: Vec2::default(),
        }
    }

    fn trooper() -> UnitSpec {
        Rules::ref5().build_trooper()
    }

    fn open() -> Surroundings<'static> {
        Surroundings {
            width: 1400.0,
            height: 900.0,
            ..Default::default()
        }
    }

    fn go(speed: f64) -> Option<MoveCommand> {
        Some(MoveCommand {
            target_speed: speed,
            turn: 0.0,
        })
    }

    #[test]
    fn step_1_clamps_speed_and_turn() {
        let t = trooper();
        let mut b = body_of(&t, 500.0, 500.0, 0.0);
        b.speed = t.top_speed;
        let (h, s) = plan(
            &b,
            MoveCommand {
                target_speed: 99.0,
                turn: 1.0,
            },
        );
        assert_eq!(s, t.top_speed);
        assert_eq!(h, t.turn_rate);
        b.speed = -t.reverse_speed;
        let (h, s) = plan(
            &b,
            MoveCommand {
                target_speed: -99.0,
                turn: -1.0,
            },
        );
        assert_eq!(s, -t.reverse_speed);
        assert_eq!(h, -t.turn_rate);
    }

    #[test]
    fn step_2_accelerates_and_brakes_by_at_most_vmax_over_15() {
        let t = trooper();
        let b = body_of(&t, 500.0, 500.0, 0.0);
        let (_, s) = plan(
            &b,
            MoveCommand {
                target_speed: 10.0,
                turn: 0.0,
            },
        );
        assert_eq!(s, t.top_speed / 15.0);
        let mut b = body_of(&t, 500.0, 500.0, 0.0);
        b.speed = t.top_speed;
        let (_, s) = plan(
            &b,
            MoveCommand {
                target_speed: 0.0,
                turn: 0.0,
            },
        );
        assert_eq!(s, t.top_speed - t.top_speed / 15.0);
    }

    #[test]
    fn step_3_an_empty_unit_stops_at_once_overriding_braking() {
        let t = trooper();
        let mut b = body_of(&t, 500.0, 500.0, 0.0);
        b.speed = t.top_speed;
        b.energy = 0.0;
        let (_, s) = plan(&b, go(t.top_speed).unwrap());
        assert_eq!(s, 0.0);
        // Partly empty: cut to what it can pay for, sign kept.
        b.energy = 0.5;
        b.speed = -t.reverse_speed;
        let (_, s) = plan(&b, go(-t.reverse_speed).unwrap());
        assert_eq!(s, -(0.5 / t.energy_per_metre));
    }

    #[test]
    fn energy_is_charged_per_metre_actually_travelled() {
        let t = trooper();
        let mut bodies = vec![body_of(&t, 500.0, 500.0, 0.0)];
        bodies[0].speed = 1.0;
        let out = resolve_movement(&open(), &mut bodies, &[go(1.0)]);
        assert_eq!(out[0].distance, 1.0);
        assert_eq!(out[0].energy_spent, 0.004 * 167.0);
        assert_eq!(bodies[0].energy, t.energy_capacity - 0.004 * 167.0);
        assert_eq!(bodies[0].pos, Vec2::new(501.0, 500.0));
        // Stopped by a wall halfway: charged for half.
        let wall = Shape::Polygon(
            Rect::from_corners(Vec2::new(509.5, 0.0), Vec2::new(600.0, 900.0))
                .to_polygon()
                .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&wall],
            ..open()
        };
        let mut bodies = vec![body_of(&t, 501.0, 500.0, 0.0)];
        bodies[0].speed = 1.0;
        let out = resolve_movement(&env, &mut bodies, &[go(1.0)]);
        assert!((out[0].distance - 0.5).abs() < 1e-12);
        assert!((out[0].energy_spent - 0.5 * 0.004 * 167.0).abs() < 1e-12);
        assert_eq!(out[0].stopped_by, Some(Stop::Obstacle(0)));
        assert_eq!(bodies[0].speed, 0.0);
        assert_eq!(bodies[0].velocity, Vec2::default());
    }

    #[test]
    fn turning_costs_nothing_and_reverse_costs_the_same() {
        let t = trooper();
        let mut a = vec![body_of(&t, 500.0, 500.0, 0.0)];
        resolve_movement(
            &open(),
            &mut a,
            &[Some(MoveCommand {
                target_speed: 0.0,
                turn: 0.2,
            })],
        );
        assert_eq!(a[0].energy, t.energy_capacity);
        let mut f = vec![body_of(&t, 500.0, 500.0, 0.0)];
        let mut r = vec![body_of(&t, 500.0, 500.0, 0.0)];
        let of = resolve_movement(&open(), &mut f, &[go(1.0)]);
        let or = resolve_movement(&open(), &mut r, &[go(-1.0)]);
        assert_eq!(of[0].energy_spent, or[0].energy_spent);
        assert_eq!(f[0].pos.x - 500.0, 500.0 - r[0].pos.x);
    }

    #[test]
    fn the_field_edge_stops_a_unit_and_it_can_leave_along_or_away() {
        let t = trooper();
        let mut b = vec![body_of(&t, 1400.0 - 8.0 - 0.5, 450.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&open(), &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, Some(Stop::Edge));
        assert!((b[0].pos.x - (1400.0 - 8.0)).abs() < 1e-9);
        // Touching the edge: moving into it goes nowhere; along it is fine.
        let out = resolve_movement(&open(), &mut b, &[go(1.0)]);
        assert_eq!(out[0].distance, 0.0);
        b[0].heading = PI / 2.0; // up the screen, along the edge
        b[0].speed = 1.0;
        let out = resolve_movement(&open(), &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, None);
        assert_eq!(out[0].distance, 1.0);
    }

    #[test]
    fn circles_triangles_and_closed_pads_stop_a_unit() {
        let t = trooper();
        let circle = Shape::Circle(Circle {
            centre: Vec2::new(520.0, 500.0),
            radius: 10.0,
        });
        let env = Surroundings {
            obstacles: vec![&circle],
            ..open()
        };
        let mut b = vec![body_of(&t, 501.5, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, Some(Stop::Obstacle(0)));
        assert!((b[0].pos.x - 502.0).abs() < 1e-9);

        // A triangle met at a vertex.
        let tri = Shape::Polygon(
            ConvexPolygon::new(vec![
                Vec2::new(510.0, 500.0),
                Vec2::new(530.0, 490.0),
                Vec2::new(530.0, 510.0),
            ])
            .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&tri],
            ..open()
        };
        let mut b = vec![body_of(&t, 501.5, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, Some(Stop::Obstacle(0)));
        assert!((b[0].pos.x - 502.0).abs() < 1e-9);

        let env = Surroundings {
            closed_pads: vec![Circle {
                centre: Vec2::new(522.0, 500.0),
                radius: 12.0,
            }],
            ..open()
        };
        let mut b = vec![body_of(&t, 501.5, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, Some(Stop::Pad(0)));
        assert!((b[0].pos.x - 502.0).abs() < 1e-9);
    }

    #[test]
    fn sliding_along_a_wall_is_free_and_moving_into_it_is_not() {
        let t = trooper();
        let wall = Shape::Polygon(
            Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(1400.0, 492.0))
                .to_polygon()
                .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&wall],
            ..open()
        };
        // Touching the wall's lower face (y = 492) from below.
        let mut b = vec![body_of(&t, 500.0, 500.0, 0.0)];
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!((out[0].distance, out[0].stopped_by), (1.0, None));
        // Angled up the screen into the wall: stops where it is.
        b[0].heading = 0.3;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].distance, 0.0);
        assert_eq!(out[0].stopped_by, Some(Stop::Obstacle(0)));
        // Angled away: free.
        b[0].heading = -0.3;
        b[0].speed = 1.0;
        let out = resolve_movement(&env, &mut b, &[go(1.0)]);
        assert_eq!(out[0].stopped_by, None);
    }

    #[test]
    fn head_on_units_stop_and_then_reverse_apart() {
        let t = trooper();
        // 16 m between surfaces' closest approach: radii 8 + 8, centres 18
        // apart, each moving 1.5 toward the other: contact after 1/3 tick.
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 518.0, 500.0, PI),
        ];
        b[0].speed = 1.5;
        b[1].speed = 1.5;
        let out = resolve_movement(&open(), &mut b, &[go(1.5), go(1.5)]);
        assert_eq!(out[0].stopped_by, Some(Stop::Body(1)));
        assert_eq!(out[1].stopped_by, Some(Stop::Body(0)));
        assert!((b[0].pos.dist(b[1].pos) - 16.0).abs() < 1e-9);
        assert_eq!((b[0].speed, b[1].speed), (0.0, 0.0));
        // Still pushing: nothing moves.
        let out = resolve_movement(&open(), &mut b, &[go(1.0), go(1.0)]);
        assert_eq!((out[0].distance, out[1].distance), (0.0, 0.0));
        // Reversing: they separate.
        let out = resolve_movement(&open(), &mut b, &[go(-1.0), go(-1.0)]);
        assert!(out[0].distance > 0.0 && out[1].distance > 0.0);
        assert_eq!((out[0].stopped_by, out[1].stopped_by), (None, None));
        assert!(b[0].pos.dist(b[1].pos) > 16.0);
    }

    #[test]
    fn touching_units_can_slide_past_each_other() {
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, PI / 2.0),
            body_of(&t, 516.0, 500.0, -PI / 2.0),
        ];
        b[0].speed = 1.0;
        b[1].speed = 1.0;
        let out = resolve_movement(&open(), &mut b, &[go(1.0), go(1.0)]);
        assert_eq!((out[0].stopped_by, out[1].stopped_by), (None, None));
        assert_eq!((out[0].distance, out[1].distance), (1.0, 1.0));
    }

    #[test]
    fn a_unit_running_into_a_stationary_one_stops_both_are_zero() {
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 517.0, 500.0, 0.0),
        ];
        b[0].speed = 1.5;
        let out = resolve_movement(&open(), &mut b, &[go(1.5), None]);
        assert_eq!(out[0].stopped_by, Some(Stop::Body(1)));
        assert_eq!(out[1].distance, 0.0);
        assert!((b[0].pos.x - 501.0).abs() < 1e-9);
    }

    #[test]
    fn a_rear_end_contact_stops_both_units() {
        // ref-5 §5: "stops every unit taking part in that contact". The
        // front unit, moving away more slowly, is stopped too.
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 517.0, 500.0, 0.0),
        ];
        b[0].speed = 1.5;
        b[1].speed = 0.5;
        let out = resolve_movement(&open(), &mut b, &[go(1.5), go(0.5)]);
        assert_eq!(out[0].stopped_by, Some(Stop::Body(1)));
        assert_eq!(out[1].stopped_by, Some(Stop::Body(0)));
        assert_eq!((b[0].speed, b[1].speed), (0.0, 0.0));
    }

    #[test]
    fn a_stopped_unit_stays_stopped_while_the_rest_carry_on() {
        // A and B collide early; C, moving freely, uses the whole tick.
        let t = trooper();
        let mut b = vec![
            body_of(&t, 500.0, 500.0, 0.0),
            body_of(&t, 517.0, 500.0, PI),
            body_of(&t, 500.0, 700.0, 0.0),
        ];
        for x in b.iter_mut() {
            x.speed = 1.5;
        }
        let out = resolve_movement(&open(), &mut b, &[go(1.5), go(1.5), go(1.5)]);
        // Gap 1 m closing at 3 m/tick: contact after a third of a tick.
        assert!((out[0].distance - 0.5).abs() < 1e-9);
        assert!((out[1].distance - 0.5).abs() < 1e-9);
        assert_eq!(out[2].distance, 1.5);
        assert_eq!(b[2].pos, Vec2::new(501.5, 700.0));
    }

    #[test]
    fn a_crowd_terminates_and_never_overlaps() {
        // 24 scouts (radius 3) in a ring of radius 30, 7.85 m apart, all
        // driving to the centre at once: they jam within a few ticks.
        let s = Rules::ref5().build_scout();
        let n = 24;
        let mut b: Vec<Body> = (0..n)
            .map(|k| {
                let a = TAU * k as f64 / n as f64;
                let p = Vec2::new(700.0, 450.0) + Vec2::from_heading(a) * 30.0;
                let mut x = body_of(&s, p.x, p.y, wrap_heading(a + PI));
                x.speed = 3.5;
                x
            })
            .collect();
        for _ in 0..20 {
            let cmds = vec![go(3.5); n];
            resolve_movement(&open(), &mut b, &cmds);
            for i in 0..n {
                for j in i + 1..n {
                    let gap = b[i].pos.dist(b[j].pos) - 6.0;
                    assert!(gap > -1e-6, "overlap {gap} between {i} and {j}");
                }
            }
        }
    }

    /// Ordering: the same bodies listed in any order give bit-identical
    /// results for each body.
    #[test]
    fn body_order_does_not_change_any_result() {
        let rules = Rules::ref5();
        let specs = [
            rules.build_trooper(),
            rules.build_scout(),
            rules.build(&reference::heavy()).unwrap(),
            rules.build(&reference::skirmisher()).unwrap(),
            rules.build(&reference::twin_beam_runner()).unwrap(),
        ];
        let wall = Shape::Polygon(
            Rect::from_corners(Vec2::new(560.0, 380.0), Vec2::new(600.0, 520.0))
                .to_polygon()
                .unwrap(),
        );
        let env = Surroundings {
            obstacles: vec![&wall],
            closed_pads: vec![Circle {
                centre: Vec2::new(500.0, 560.0),
                radius: 12.0,
            }],
            ..open()
        };
        let mut base: Vec<Body> = vec![
            body_of(&specs[0], 520.0, 450.0, 0.0),
            body_of(&specs[1], 545.0, 452.0, PI),
            body_of(&specs[2], 500.0, 520.0, -PI / 2.0),
            body_of(&specs[3], 540.0, 470.0, 2.5),
            body_of(&specs[4], 535.0, 400.0, 0.0),
        ];
        for x in base.iter_mut() {
            x.speed = x.mobility.top_speed;
        }
        let cmds: Vec<Option<MoveCommand>> = vec![
            go(9.0),
            Some(MoveCommand {
                target_speed: 9.0,
                turn: 0.1,
            }),
            go(9.0),
            go(-9.0),
            go(9.0),
        ];
        let run = |order: &[usize]| -> Vec<(Body, Vec<MoveOutcome>)> {
            let mut result: Vec<(Option<Body>, Vec<MoveOutcome>)> =
                vec![(None, vec![]); order.len()];
            let mut bodies: Vec<Body> = order.iter().map(|&i| base[i].clone()).collect();
            for _ in 0..30 {
                let c: Vec<_> = order.iter().map(|&i| cmds[i]).collect();
                let out = resolve_movement(&env, &mut bodies, &c);
                for (k, &i) in order.iter().enumerate() {
                    // Map body-index stops back to original ids.
                    let mut o = out[k].clone();
                    if let Some(Stop::Body(j)) = o.stopped_by {
                        o.stopped_by = Some(Stop::Body(order[j]));
                    }
                    result[i].0 = Some(bodies[k].clone());
                    result[i].1.push(o);
                }
            }
            result.into_iter().map(|(b, o)| (b.unwrap(), o)).collect()
        };
        let a = run(&[0, 1, 2, 3, 4]);
        // The scene exercises every kind of stop, so the comparison means
        // something.
        let stops: Vec<Stop> = a
            .iter()
            .flat_map(|(_, o)| o.iter().filter_map(|x| x.stopped_by))
            .collect();
        assert!(stops.iter().any(|s| matches!(s, Stop::Body(_))));
        assert!(stops.iter().any(|s| matches!(s, Stop::Obstacle(_))));
        assert!(stops.iter().any(|s| matches!(s, Stop::Pad(_))));
        for order in [[4, 3, 2, 1, 0], [2, 0, 4, 1, 3], [1, 4, 0, 3, 2]] {
            assert_eq!(run(&order), a, "{order:?}");
        }
    }

    #[test]
    fn recharge_is_capped() {
        assert_eq!(recharge(99.5, 100.0, 1.2), 100.0);
        assert_eq!(recharge(10.0, 100.0, 1.2), 11.2);
    }

    #[test]
    fn a_unit_that_can_pay_runs_indefinitely_and_one_that_cannot_slows() {
        // ref-5 §5: a fast design with a small plant sprints, then slows.
        let rules = Rules::ref5();
        let runner = rules.build(&reference::twin_beam_runner()).unwrap();
        let mut b = vec![body_of(&runner, 100.0, 100.0, 0.0)];
        let mut env = open();
        env.width = 1e7;
        let mut slowest_late = f64::INFINITY;
        for tick in 0..2000 {
            b[0].energy = recharge(b[0].energy, runner.energy_capacity, runner.recharge);
            resolve_movement(&env, &mut b, &[go(runner.top_speed)]);
            if tick > 1500 {
                slowest_late = slowest_late.min(b[0].speed);
            }
        }
        // Sustainable speed: recharge ÷ energy per metre.
        let sustainable = runner.recharge / runner.energy_per_metre;
        assert!(sustainable < runner.top_speed);
        assert!((slowest_late - sustainable).abs() < 1e-6);
    }

    #[test]
    fn halt_is_the_stun_hook() {
        let t = trooper();
        let mut b = body_of(&t, 500.0, 500.0, 1.0);
        b.speed = 1.2;
        halt(&mut b);
        assert_eq!(b.speed, 0.0);
        assert_eq!(b.heading, 1.0);
    }
}
