//! Colours (docs/look.md). Plain functions, so the choices are tested.

use eframe::egui::Color32;

/// The field's background, ksim's near-black blue.
pub const BACKGROUND: Color32 = Color32::from_rgb(7, 10, 16);
/// Obstacle fill and edge.
pub const OBSTACLE_FILL: Color32 = Color32::from_rgb(30, 40, 58);
pub const OBSTACLE_EDGE: Color32 = Color32::from_rgb(84, 100, 130);
/// Secondary text on the panels.
pub const SECONDARY_TEXT: Color32 = Color32::from_rgb(154, 166, 184);
/// Ground markings that belong to no team (an unused gate, its pads).
pub const GROUND: Color32 = Color32::from_rgb(52, 62, 82);
/// The flash of a valid hit, and the light of a protected unit.
pub const FLASH: Color32 = Color32::from_rgb(255, 255, 255);
/// The reboot light of a stunned unit.
pub const REBOOT: Color32 = Color32::from_rgb(255, 214, 102);

/// Team colours, by gate: ksim's orange and cyan, then three chosen to sit
/// with them and stay apart for colour-blind viewers (see the test, and
/// docs/look.md).
pub const TEAMS: [Color32; 5] = [
    Color32::from_rgb(255, 180, 84),
    Color32::from_rgb(79, 214, 255),
    Color32::from_rgb(255, 110, 170),
    Color32::from_rgb(240, 70, 90),
    Color32::from_rgb(160, 130, 255),
];

/// Shot colours: a paler tint of each team colour. The first two are
/// ksim's tracer colours; the rest are mixed toward white the same way.
pub const SHOTS: [Color32; 5] = [
    Color32::from_rgb(255, 226, 170),
    Color32::from_rgb(190, 240, 255),
    tint(TEAMS[2]),
    tint(TEAMS[3]),
    tint(TEAMS[4]),
];

/// How far a shot tint moves from the team colour toward white.
const TINT: u32 = 55;

const fn mix(c: u8) -> u8 {
    (c as u32 + (255 - c as u32) * TINT / 100) as u8
}

/// A team colour moved part of the way to white.
pub const fn tint(c: Color32) -> Color32 {
    Color32::from_rgb(mix(c.r()), mix(c.g()), mix(c.b()))
}

/// The colour of the team at `gate` (gates are numbered from 1).
pub fn team(gate: u32) -> Color32 {
    TEAMS[(gate.max(1) as usize - 1) % TEAMS.len()]
}

/// The shot colour of the team at `gate`.
pub fn shot(gate: u32) -> Color32 {
    SHOTS[(gate.max(1) as usize - 1) % SHOTS.len()]
}

/// `c` at `alpha` (0 to 1) of full opacity.
pub fn faded(c: Color32, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Panels: the background at about 85% opacity.
pub fn panel() -> Color32 {
    faded(BACKGROUND, 0.85)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colours_taken_from_ksim_are_exact() {
        assert_eq!(team(1), Color32::from_rgb(255, 180, 84));
        assert_eq!(team(2), Color32::from_rgb(79, 214, 255));
        assert_eq!(shot(1), Color32::from_rgb(255, 226, 170));
        assert_eq!(shot(2), Color32::from_rgb(190, 240, 255));
        assert_eq!(panel().a(), 217);
    }

    #[test]
    fn a_shot_tint_is_paler_than_its_team() {
        for (t, s) in TEAMS.iter().zip(SHOTS) {
            assert!(s.r() >= t.r() && s.g() >= t.g() && s.b() >= t.b());
            assert_ne!(*t, s);
        }
        // The rule comes within sixteen levels of ksim's own two tints.
        let near = |a: Color32, b: Color32| {
            (a.r() as i32 - b.r() as i32).abs() <= 16
                && (a.g() as i32 - b.g() as i32).abs() <= 16
                && (a.b() as i32 - b.b() as i32).abs() <= 16
        };
        assert!(near(tint(TEAMS[0]), SHOTS[0]));
        assert!(near(tint(TEAMS[1]), SHOTS[1]));
    }

    #[test]
    fn gates_wrap_onto_five_colours() {
        assert_eq!(team(6), team(1));
        assert_eq!(team(0), team(1));
        assert_eq!(shot(5), SHOTS[4]);
    }

    #[expect(clippy::disallowed_methods, reason = "drawing only")]
    fn linear(c: u8) -> f64 {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    /// CIELAB from linear RGB (D65).
    #[expect(clippy::disallowed_methods, reason = "drawing only")]
    fn lab(rgb: [f64; 3]) -> [f64; 3] {
        let [r, g, b] = rgb.map(|v| v.clamp(0.0, 1.0));
        let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
        let f = |t: f64| {
            if t > 0.008856 {
                t.cbrt()
            } else {
                7.787 * t + 16.0 / 116.0
            }
        };
        [
            116.0 * f(y) - 16.0,
            500.0 * (f(x) - f(y)),
            200.0 * (f(y) - f(z)),
        ]
    }

    /// Full-severity protanopia, deuteranopia and tritanopia (Machado,
    /// Oliveira and Fernandes 2009), in linear RGB; and normal vision.
    const VISION: [[[f64; 3]; 3]; 4] = [
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [
            [0.152286, 1.052583, -0.204868],
            [0.114503, 0.786281, 0.099216],
            [-0.003882, -0.048116, 1.051998],
        ],
        [
            [0.367322, 0.860646, -0.227968],
            [0.280085, 0.672501, 0.047413],
            [-0.011820, 0.042940, 0.968881],
        ],
        [
            [1.255528, -0.076749, -0.178779],
            [-0.078411, 0.930809, 0.147602],
            [0.004733, 0.691367, 0.303900],
        ],
    ];

    fn seen(c: Color32, m: &[[f64; 3]; 3]) -> [f64; 3] {
        let v = [linear(c.r()), linear(c.g()), linear(c.b())];
        lab(m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2]))
    }

    #[expect(clippy::disallowed_methods, reason = "drawing only")]
    fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    #[test]
    fn team_colours_stay_apart_for_colour_blind_viewers() {
        // Every pair, under normal vision and each full colour-vision
        // deficiency, at least this far apart in CIELAB (about 2.3 is a
        // just-noticeable difference; 25 reads as plainly different).
        let mut worst = f64::MAX;
        for m in &VISION {
            for (i, a) in TEAMS.iter().enumerate() {
                for b in &TEAMS[i + 1..] {
                    worst = worst.min(distance(seen(*a, m), seen(*b, m)));
                }
            }
        }
        assert!(worst >= 25.0, "closest pair only {worst:.1} apart");
    }

    #[test]
    fn team_colours_are_light_enough_for_the_dark_field() {
        for c in TEAMS {
            assert!(seen(c, &VISION[0])[0] >= 55.0, "{c:?} too dark");
        }
    }
}
