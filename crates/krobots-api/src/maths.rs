//! The league's floating-point functions: the same answer on every machine.
//!
//! A segment must not depend on which machine played it (ruleset §10.3:
//! the same seed, rosters, controllers and build play out identically), and
//! one changed bit in a heading is enough to make two matches diverge.
//! Rust promises exact results for `+ - * / %`, `sqrt`, `rem_euclid`,
//! `floor`, `ceil` and `round`, but not for the sines and their relatives:
//! the standard library documents those as having "unspecified precision",
//! and on most platforms calls the C library, whose last bits differ
//! between Windows and Linux (korg work item 5617: seed 19 ended early on
//! one and at the tick limit on the other).
//!
//! So every simulation, spec-unit and team calculation uses the functions
//! here instead. They come from the `libm` crate, which is plain Rust
//! arithmetic, pinned to one exact version so that an upgrade can never
//! move a result silently. `clippy.toml` bans the standard methods, and the
//! crates that decide a result forbid that lint, so `x.sin()` there fails
//! `just check` and names the function to use.
//!
//! Angles are radians, and arguments keep the standard library's order:
//! `y.atan2(x)` is `atan2(y, x)`.
//!
//! Raising to a small whole power is a multiplication: write `x * x`, not
//! `x.powi(2)`, whose precision is also unspecified.

// The 32-bit x86 processors without SSE2 compute in 80-bit registers, so
// even addition can round differently there. No result could be compared.
#[cfg(all(target_arch = "x86", not(target_feature = "sse2")))]
compile_error!("krobots needs exact 64-bit floating point: x86 without SSE2 is not supported");

/// Sine.
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Cosine.
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// Tangent.
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

/// Arcsine, in `[−π/2, π/2]`; not a number outside `[−1, 1]`.
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// Arccosine, in `[0, π]`; not a number outside `[−1, 1]`.
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

/// Arctangent, in `[−π/2, π/2]`.
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

/// The angle of the point `(x, y)`, in `[−π, π]`: `y` comes first, as in
/// the standard library's `y.atan2(x)`.
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// The length of the vector `(x, y)`.
pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}

/// `e` to the power `x`.
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// The natural logarithm.
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

/// `x` to the power `y`.
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// Degrees to radians: one multiplication by the nearest `f64` to `π/180`.
pub fn radians(degrees: f64) -> f64 {
    degrees * (std::f64::consts::PI / 180.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

    /// The same numbers in `[0, 1)` on every machine (xorshift64).
    struct Inputs(u64);

    impl Inputs {
        fn unit(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }

        fn between(&mut self, low: f64, high: f64) -> f64 {
            low + (high - low) * self.unit()
        }
    }

    /// Folds the exact bits of `f` over 100,000 fixed inputs.
    fn fold(f: impl Fn(&mut Inputs) -> f64) -> u64 {
        let mut inputs = Inputs(0x9e37_79b9_7f4a_7c15);
        (0..100_000).fold(0xcbf2_9ce4_8422_2325, |h: u64, _| {
            (h.rotate_left(5) ^ f(&mut inputs).to_bits()).wrapping_mul(0x0000_0100_0000_01b3)
        })
    }

    /// Every function gives these exact bits on every machine. If one line
    /// fails on one platform only, that function depends on the platform;
    /// if it fails everywhere, the pinned `libm` moved. Either way every
    /// recorded result is in doubt: find out why before touching a figure.
    #[test]
    fn every_function_gives_the_same_bits_on_every_machine() {
        let got = [
            ("sin", fold(|i| sin(i.between(-7.0, 7.0)))),
            ("sin, large", fold(|i| sin(i.between(-1e9, 1e9)))),
            ("cos", fold(|i| cos(i.between(-7.0, 7.0)))),
            ("cos, large", fold(|i| cos(i.between(-1e9, 1e9)))),
            ("tan", fold(|i| tan(i.between(-7.0, 7.0)))),
            ("asin", fold(|i| asin(i.between(-1.0, 1.0)))),
            ("acos", fold(|i| acos(i.between(-1.0, 1.0)))),
            ("atan", fold(|i| atan(i.between(-50.0, 50.0)))),
            (
                "atan2",
                fold(|i| atan2(i.between(-900.0, 900.0), i.between(-1400.0, 1400.0))),
            ),
            (
                "hypot",
                fold(|i| hypot(i.between(-1400.0, 1400.0), i.between(-900.0, 900.0))),
            ),
            ("exp", fold(|i| exp(i.between(-50.0, 50.0)))),
            ("ln", fold(|i| ln(i.between(0.0, 1000.0)))),
            (
                "pow",
                fold(|i| pow(i.between(0.0, 100.0), i.between(-5.0, 5.0))),
            ),
            ("radians", fold(|i| radians(i.between(-720.0, 720.0)))),
            // The operations left to the standard library, which promises
            // them exact; `%` may still be a C library call underneath.
            ("sqrt", fold(|i| i.between(0.0, 1e6).sqrt())),
            ("rem_euclid", fold(|i| i.between(-1e4, 1e4).rem_euclid(TAU))),
            (
                "%",
                fold(|i| i.between(-1e9, 1e9) % i.between(0.001, 100.0)),
            ),
        ];
        let want: [(&str, u64); 17] = [
            ("sin", 0x3651_05a2_338f_cc58),
            ("sin, large", 0x4541_68ae_6d7f_6155),
            ("cos", 0x9ad7_e812_defd_8084),
            ("cos, large", 0x738a_61b7_ac6e_afba),
            ("tan", 0xfe2a_38de_9efd_f55d),
            ("asin", 0xa5ff_3e5a_cc8e_44a0),
            ("acos", 0x0d1b_fa0a_daef_b7f3),
            ("atan", 0x7375_e749_add8_e91c),
            ("atan2", 0x58f1_6285_e842_7daa),
            ("hypot", 0x1491_9557_6e13_d60e),
            ("exp", 0xcefb_7126_c487_ac8b),
            ("ln", 0x9c8e_a700_0ae2_d070),
            ("pow", 0xcc5b_6dc4_73a2_56f4),
            ("radians", 0xd35d_d04a_816d_c698),
            ("sqrt", 0xf630_a716_7af5_286b),
            ("rem_euclid", 0xa9fd_702c_4ed2_25fa),
            ("%", 0x1927_6938_0657_c6d6),
        ];
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g, w, "all of them: {got:#x?}");
        }
    }

    #[test]
    fn the_functions_are_the_ones_they_are_named_for() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-15, "{a} {b}");
        assert_eq!((sin(0.0), cos(0.0), tan(0.0)), (0.0, 1.0, 0.0));
        near(sin(FRAC_PI_2), 1.0);
        near(cos(PI), -1.0);
        near(tan(FRAC_PI_4), 1.0);
        assert_eq!(asin(1.0), FRAC_PI_2);
        assert_eq!((acos(1.0), acos(-1.0)), (0.0, PI));
        near(atan(1.0), FRAC_PI_4);
        // The argument order: straight up is (y, x) = (1, 0).
        assert_eq!(atan2(1.0, 0.0), FRAC_PI_2);
        assert_eq!(atan2(0.0, 1.0), 0.0);
        assert_eq!(hypot(3.0, 4.0), 5.0);
        assert_eq!((exp(0.0), ln(1.0)), (1.0, 0.0));
        assert_eq!(pow(2.0, 10.0), 1024.0);
        assert_eq!(radians(180.0), PI);
    }
}
