//! Lob geometry (ruleset v9 §5.2, ref-8 §4.6): where a lob lands and whom
//! its blast covers.

use crate::beam::unit_draw;
use crate::geom::Vec2;
use crate::segment::derive_seed;
use krobots_api::maths;

/// The spatial tolerance of lob geometry, metres (ref-8 §4.6 [council]):
/// "a spatial discrepancy of at most `1e-9 m` is treated as equality when
/// testing the field boundary, either limit of the emitter's range, and the
/// blast radius."
pub const LOB_EPSILON: f64 = 1e-9;

/// The purpose word for a lob's scatter-radius draw `u` (ref-8 §4.9
/// [council]: "Beam accuracy, lob scatter radius and lob scatter direction
/// have distinct draw purposes").
pub const LOB_RADIUS_PURPOSE: u64 = 0x6c6f_625f_7268_6f00; // "lob_rho"

/// The purpose word for a lob's scatter-direction draw `v`.
pub const LOB_DIRECTION_PURPOSE: u64 = 0x6c6f_625f_7068_6900; // "lob_phi"

/// The two scatter draws `(u, v)` for one lob, each from its own purpose
/// and the shot's event identity: segment seed, launch tick, stable
/// firing-unit identity and emitter number (ref-8 §4.9 [council]).
pub fn scatter_draws(seed: u64, launch_tick: u32, firer: u64, emitter: usize) -> (f64, f64) {
    let draw = |purpose| {
        unit_draw(derive_seed(
            seed,
            &[purpose, u64::from(launch_tick), firer, emitter as u64],
        ))
    };
    (draw(LOB_RADIUS_PURPOSE), draw(LOB_DIRECTION_PURPOSE))
}

/// The impact point (ref-8 §4.6):
///
/// ```text
/// ρ = fraction × launch_distance × sqrt(u)
/// φ = 2π × v
/// impact = aim + ρ × (cos φ, sin φ)
/// ```
///
/// with `fraction` the catalogue's scatter fraction (0.03 in ref-8), so the
/// same figure feeds validity check 3. Not clamped to the field: "The
/// impact point may fall outside the field. It is not clamped or redrawn".
pub fn impact(aim: Vec2, launch_distance: f64, fraction: f64, u: f64, v: f64) -> Vec2 {
    let rho = fraction * launch_distance * u.sqrt();
    let phi = std::f64::consts::TAU * v;
    aim + Vec2::new(maths::cos(phi), maths::sin(phi)) * rho
}

/// Whether a unit centred at `centre` is in the blast: "Every unit whose
/// centre is within the blast radius of the impact point takes the full
/// power" (ref-8 §4.6), and "A unit whose centre is within this tolerance
/// of the blast boundary is inside the blast" ([`LOB_EPSILON`]). Unit
/// radius does not extend the reach, and nothing screens it (ruleset §5.2:
/// "whatever cover stands between").
pub fn in_blast(impact: Vec2, blast_radius: f64, centre: Vec2) -> bool {
    impact.dist(centre) <= blast_radius + LOB_EPSILON
}

/// An aim coordinate on `[0, size]`, set to the boundary if it is within
/// [`LOB_EPSILON`] of it; `None` if it is farther outside (ref-8 §4.6
/// [council]: "An aim coordinate within this tolerance of a field boundary
/// is set to that boundary").
pub fn aim_coordinate(c: f64, size: f64) -> Option<f64> {
    // Nearness to a boundary first, from inside or out (D1, korg:5564).
    if c.abs() <= LOB_EPSILON {
        Some(0.0)
    } else if (c - size).abs() <= LOB_EPSILON {
        Some(size)
    } else {
        (0.0..=size).contains(&c).then_some(c)
    }
}

/// A launch distance against the emitter's limits: set to a limit if
/// within [`LOB_EPSILON`] of it, `None` if outside them ("A distance within
/// this tolerance of a range limit is treated as that limit for acceptance
/// and scatter").
pub fn launch_distance(d: f64, min: f64, max: f64) -> Option<f64> {
    if (d - min).abs() <= LOB_EPSILON {
        Some(min)
    } else if (d - max).abs() <= LOB_EPSILON {
        Some(max)
    } else {
        (min..=max).contains(&d).then_some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WI 5551's three regression cases for a 20 m blast: "impact at
    /// `(-5,100)` with an eligible unit at `(10,100)` is a hit; an eligible
    /// L chassis with its centre 21 m from impact is unaffected despite
    /// footprint overlap; an eligible unit exactly 20 m away is hit."
    #[test]
    fn the_blast_reaches_centres_only_and_off_the_field() {
        let off = Vec2::new(-5.0, 100.0);
        assert!(in_blast(off, 20.0, Vec2::new(10.0, 100.0)));
        let at = Vec2::new(300.0, 300.0);
        // An L chassis (radius 12) 21 m away: its footprint reaches to 9 m
        // from the impact, well inside the blast disc, but its centre does
        // not.
        assert!(!in_blast(at, 20.0, Vec2::new(321.0, 300.0)));
        assert!(in_blast(at, 20.0, Vec2::new(320.0, 300.0)));
        assert!(in_blast(at, 20.0, Vec2::new(300.0, 280.0)));
    }

    /// ref-8 §4.6: "That is uniform over a disc: 12 m radius at 400 m, 18 m
    /// at 600 m." The extremes of the formula: `u = 0` lands on the aim,
    /// `u → 1` at the disc's edge, `v` turns it about.
    #[test]
    fn scatter_is_bounded_by_three_percent_of_the_launch_distance() {
        let aim = Vec2::new(500.0, 500.0);
        assert_eq!(impact(aim, 400.0, 0.03, 0.0, 0.3), aim);
        let edge = impact(aim, 400.0, 0.03, 1.0, 0.0);
        assert!((edge - Vec2::new(512.0, 500.0)).len() < 1e-12);
        let edge = impact(aim, 600.0, 0.03, 1.0, 0.25);
        assert!((edge - Vec2::new(500.0, 518.0)).len() < 1e-12);
        // The largest draw below 1 rounds to the disc's edge, not past it.
        let top = 1.0 - f64::EPSILON / 2.0;
        assert!(aim.dist(impact(aim, 400.0, 0.03, top, 0.7)) <= 12.0 + 1e-12);
    }

    /// The scatter is uniform over the disc (WI 5551: "the scatter
    /// distribution is tested"). Over 40 000 shots drawn from real event
    /// identities: the share inside half the radius is a quarter (area),
    /// each quadrant holds a quarter, and the mean lands on the aim. Bounds
    /// are five standard errors.
    #[test]
    fn scatter_is_uniform_over_the_disc() {
        let aim = Vec2::new(0.0, 0.0);
        let n = 40_000;
        let (mut inner, mut quads, mut sum) = (0usize, [0usize; 4], Vec2::default());
        for k in 0..n {
            let (u, v) = scatter_draws(20261219, k as u32, 7, 1);
            let p = impact(aim, 400.0, 0.03, u, v);
            assert!(p.len() <= 12.0 + 1e-12);
            if p.len() < 6.0 {
                inner += 1;
            }
            quads[usize::from(p.x < 0.0) * 2 + usize::from(p.y < 0.0)] += 1;
            sum = sum + p;
        }
        let share = |c: usize| c as f64 / n as f64;
        let se = (0.25f64 * 0.75 / n as f64).sqrt();
        assert!((share(inner) - 0.25).abs() < 5.0 * se, "{}", share(inner));
        for q in quads {
            assert!((share(q) - 0.25).abs() < 5.0 * se, "{quads:?}");
        }
        // Each coordinate has variance R²/4 = 36 over the disc.
        let mean_se = (36.0f64 / n as f64).sqrt();
        assert!((sum.x / n as f64).abs() < 5.0 * mean_se);
        assert!((sum.y / n as f64).abs() < 5.0 * mean_se);
    }

    /// The two draws have distinct purposes, and neither is the beam's.
    #[test]
    fn the_scatter_draws_have_their_own_purposes() {
        use crate::beam::BEAM_ACCURACY_PURPOSE;
        let ps = [
            BEAM_ACCURACY_PURPOSE,
            LOB_RADIUS_PURPOSE,
            LOB_DIRECTION_PURPOSE,
        ];
        assert!(ps[0] != ps[1] && ps[1] != ps[2] && ps[0] != ps[2]);
        let (u, v) = scatter_draws(1, 2, 3, 4);
        assert_ne!(u, v);
        let beam = unit_draw(derive_seed(1, &[BEAM_ACCURACY_PURPOSE, 2, 3, 4]));
        assert_ne!(u, beam);
        assert_ne!(v, beam);
    }
}
