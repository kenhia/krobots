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
//! Two other things the standard library leaves open are settled here:
//!
//! - **Not-a-number results.** An invalid argument gives a NaN whose sign
//!   and payload Rust does not fix, and the hash and the order records keep
//!   every bit. Each function here returns [`NAN`] instead.
//! - **`0.0` against `-0.0`.** The standard `min` and `max` may return
//!   either. [`min`] here returns the negative zero and [`max`] the positive
//!   one, whichever comes first.
//!
//! Raising to a small whole power is a multiplication: write `x * x`, not
//! `x.powi(2)`, whose precision is also unspecified.

// The 32-bit x86 processors without SSE2 compute in 80-bit registers, so
// even addition can round differently there. No result could be compared.
#[cfg(all(target_arch = "x86", not(target_feature = "sse2")))]
compile_error!("krobots needs exact 64-bit floating point: x86 without SSE2 is not supported");

/// The version of this numerical contract, recorded with every result
/// (ruleset §10.3). Change it whenever a function here changes any bit of
/// any answer, an upgrade of `libm` included: results on either side of the
/// change are not comparable.
pub const MATHS_VERSION: &str = "krobots-maths-1";

/// The one not-a-number these functions return.
pub const NAN: f64 = f64::from_bits(0x7ff8_0000_0000_0000);

/// `x`, or [`NAN`] for any not-a-number. Infinities and both zeros pass
/// through.
#[inline]
fn settled(x: f64) -> f64 {
    if x.is_nan() {
        NAN
    } else {
        x
    }
}

/// Sine.
#[inline]
pub fn sin(x: f64) -> f64 {
    settled(libm::sin(x))
}

/// Cosine.
#[inline]
pub fn cos(x: f64) -> f64 {
    settled(libm::cos(x))
}

/// Tangent.
#[inline]
pub fn tan(x: f64) -> f64 {
    settled(libm::tan(x))
}

/// Arcsine, in `[−π/2, π/2]`; [`NAN`] outside `[−1, 1]`.
#[inline]
pub fn asin(x: f64) -> f64 {
    settled(libm::asin(x))
}

/// Arccosine, in `[0, π]`; [`NAN`] outside `[−1, 1]`.
#[inline]
pub fn acos(x: f64) -> f64 {
    settled(libm::acos(x))
}

/// Arctangent, in `[−π/2, π/2]`.
#[inline]
pub fn atan(x: f64) -> f64 {
    settled(libm::atan(x))
}

/// The angle of the point `(x, y)`, in `[−π, π]`: `y` comes first, as in
/// the standard library's `y.atan2(x)`.
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    settled(libm::atan2(y, x))
}

/// The length of the vector `(x, y)`.
#[inline]
pub fn hypot(x: f64, y: f64) -> f64 {
    settled(libm::hypot(x, y))
}

/// `e` to the power `x`.
#[inline]
pub fn exp(x: f64) -> f64 {
    settled(libm::exp(x))
}

/// The natural logarithm; [`NAN`] below zero.
#[inline]
pub fn ln(x: f64) -> f64 {
    settled(libm::log(x))
}

/// `x` to the power `y`; [`NAN`] for a negative `x` and a fractional `y`.
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    settled(libm::pow(x, y))
}

/// Degrees to radians: one multiplication by the nearest `f64` to `π/180`.
#[inline]
pub fn radians(degrees: f64) -> f64 {
    settled(degrees * (std::f64::consts::PI / 180.0))
}

/// The lesser number. If one argument is not a number, the other; if both,
/// [`NAN`]. Of `0.0` and `-0.0`, `-0.0`.
#[inline]
pub fn min(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else if a > b {
        b
    } else {
        // Equal numbers have equal bits, except the two zeros: keep a sign.
        settle_tie(a, b, a.to_bits() | b.to_bits())
    }
}

/// The greater number. If one argument is not a number, the other; if both,
/// [`NAN`]. Of `0.0` and `-0.0`, `0.0`.
#[inline]
pub fn max(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else if a < b {
        b
    } else {
        // As in `min`, but both must carry a sign for it to stay.
        settle_tie(a, b, a.to_bits() & b.to_bits())
    }
}

/// What [`min`] and [`max`] return for equal numbers (`tied`, as bits) or
/// when either is not a number.
#[inline]
fn settle_tie(a: f64, b: f64, tied: u64) -> f64 {
    if a == b {
        f64::from_bits(tied)
    } else if a.is_nan() {
        settled(b)
    } else {
        a
    }
}

/// `x` held to `[low, high]`. A value equal to a bound comes back as it
/// was, its own zero included; not-a-number gives [`NAN`].
///
/// # Panics
///
/// If `low > high`, or either bound is not a number.
#[inline]
pub fn clamp(x: f64, low: f64, high: f64) -> f64 {
    assert!(low <= high, "clamp: low {low:?}, high {high:?}");
    if x < low {
        low
    } else if x > high {
        high
    } else {
        settled(x)
    }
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

    /// The edges, where a different implementation is likeliest to differ:
    /// both zeros, the axes, the ends of each domain, the neighbours of the
    /// multiples of `π/2`, overflow, underflow and not-a-number. Exact
    /// bits, because `==` cannot tell `0.0` from `-0.0`; the rule in
    /// [`every_function_gives_the_same_bits_on_every_machine`] applies here
    /// too.
    #[test]
    #[rustfmt::skip]
    fn boundary_vectors_give_the_same_bits_on_every_machine() {
        let vectors: &[(&str, f64, u64)] = &[
            ("sin(0.0)", sin(0.0), 0x0000_0000_0000_0000),
            ("sin(-0.0)", sin(-0.0), 0x8000_0000_0000_0000),
            ("sin(FRAC_PI_2)", sin(FRAC_PI_2), 0x3ff0_0000_0000_0000),
            ("sin(-FRAC_PI_2)", sin(-FRAC_PI_2), 0xbff0_0000_0000_0000),
            ("sin(PI)", sin(PI), 0x3ca1_a626_3314_5c07),
            ("sin(-PI)", sin(-PI), 0xbca1_a626_3314_5c07),
            ("sin(TAU)", sin(TAU), 0xbcb1_a626_3314_5c07),
            ("sin(-TAU)", sin(-TAU), 0x3cb1_a626_3314_5c07),
            ("sin(FRAC_PI_2.next_up())", sin(FRAC_PI_2.next_up()), 0x3ff0_0000_0000_0000),
            ("sin(FRAC_PI_2.next_down())", sin(FRAC_PI_2.next_down()), 0x3ff0_0000_0000_0000),
            ("sin(PI.next_up())", sin(PI.next_up()), 0xbcb7_2cec_e675_d1fd),
            ("sin(PI.next_down())", sin(PI.next_down()), 0x3cc4_6989_8cc5_1702),
            ("sin(TAU.next_up())", sin(TAU.next_up()), 0x3cc7_2cec_e675_d1fd),
            ("sin(TAU.next_down())", sin(TAU.next_down()), 0xbcd4_6989_8cc5_1702),
            ("sin((-PI).next_up())", sin((-PI).next_up()), 0xbcc4_6989_8cc5_1702),
            ("sin((-PI).next_down())", sin((-PI).next_down()), 0x3cb7_2cec_e675_d1fd),
            ("sin(1e9)", sin(1e9), 0x3fe1_778c_ae83_c69b),
            ("sin(-1e15)", sin(-1e15), 0xbfeb_76f8_8136_ceba),
            ("sin(1e22)", sin(1e22), 0xbfeb_453a_b76b_f397),
            ("sin(f64::MAX)", sin(f64::MAX), 0x3f74_52fc_98b3_4e97),
            ("sin(f64::INFINITY)", sin(f64::INFINITY), 0x7ff8_0000_0000_0000),
            ("sin(f64::NAN)", sin(f64::NAN), 0x7ff8_0000_0000_0000),
            ("cos(0.0)", cos(0.0), 0x3ff0_0000_0000_0000),
            ("cos(-0.0)", cos(-0.0), 0x3ff0_0000_0000_0000),
            ("cos(FRAC_PI_2)", cos(FRAC_PI_2), 0x3c91_a626_3314_5c07),
            ("cos(-FRAC_PI_2)", cos(-FRAC_PI_2), 0x3c91_a626_3314_5c07),
            ("cos(PI)", cos(PI), 0xbff0_0000_0000_0000),
            ("cos(-PI)", cos(-PI), 0xbff0_0000_0000_0000),
            ("cos(TAU)", cos(TAU), 0x3ff0_0000_0000_0000),
            ("cos(-TAU)", cos(-TAU), 0x3ff0_0000_0000_0000),
            ("cos(FRAC_PI_2.next_up())", cos(FRAC_PI_2.next_up()), 0xbca7_2cec_e675_d1fd),
            ("cos(FRAC_PI_2.next_down())", cos(FRAC_PI_2.next_down()), 0x3cb4_6989_8cc5_1702),
            ("cos(PI.next_up())", cos(PI.next_up()), 0xbff0_0000_0000_0000),
            ("cos(PI.next_down())", cos(PI.next_down()), 0xbff0_0000_0000_0000),
            ("cos(TAU.next_up())", cos(TAU.next_up()), 0x3ff0_0000_0000_0000),
            ("cos(TAU.next_down())", cos(TAU.next_down()), 0x3ff0_0000_0000_0000),
            ("cos((-PI).next_up())", cos((-PI).next_up()), 0xbff0_0000_0000_0000),
            ("cos((-PI).next_down())", cos((-PI).next_down()), 0xbff0_0000_0000_0000),
            ("cos(1e9)", cos(1e9), 0x3fea_cff8_c736_4234),
            ("cos(-1e15)", cos(-1e15), 0xbfe0_6c15_4609_d33e),
            ("cos(1e22)", cos(1e22), 0x3fe0_be2c_ef01_c8f4),
            ("cos(f64::MAX)", cos(f64::MAX), 0xbfef_ffe6_2ecf_ab75),
            ("cos(f64::INFINITY)", cos(f64::INFINITY), 0x7ff8_0000_0000_0000),
            ("cos(f64::NAN)", cos(f64::NAN), 0x7ff8_0000_0000_0000),
            ("tan(0.0)", tan(0.0), 0x0000_0000_0000_0000),
            ("tan(-0.0)", tan(-0.0), 0x8000_0000_0000_0000),
            ("tan(FRAC_PI_2)", tan(FRAC_PI_2), 0x434d_0296_7c31_cdb5),
            ("tan(-FRAC_PI_2)", tan(-FRAC_PI_2), 0xc34d_0296_7c31_cdb5),
            ("tan(PI)", tan(PI), 0xbca1_a626_3314_5c07),
            ("tan(-PI)", tan(-PI), 0x3ca1_a626_3314_5c07),
            ("tan(TAU)", tan(TAU), 0xbcb1_a626_3314_5c07),
            ("tan(-TAU)", tan(-TAU), 0x3cb1_a626_3314_5c07),
            ("tan(FRAC_PI_2.next_up())", tan(FRAC_PI_2.next_up()), 0xc336_17a1_5494_767a),
            ("tan(FRAC_PI_2.next_down())", tan(FRAC_PI_2.next_down()), 0x4329_153d_9443_ed0b),
            ("tan(PI.next_up())", tan(PI.next_up()), 0x3cb7_2cec_e675_d1fd),
            ("tan(PI.next_down())", tan(PI.next_down()), 0xbcc4_6989_8cc5_1702),
            ("tan(TAU.next_up())", tan(TAU.next_up()), 0x3cc7_2cec_e675_d1fd),
            ("tan(TAU.next_down())", tan(TAU.next_down()), 0xbcd4_6989_8cc5_1702),
            ("tan((-PI).next_up())", tan((-PI).next_up()), 0x3cc4_6989_8cc5_1702),
            ("tan((-PI).next_down())", tan((-PI).next_down()), 0xbcb7_2cec_e675_d1fd),
            ("tan(1e9)", tan(1e9), 0x3fe4_d8b2_49e3_dba7),
            ("tan(-1e15)", tan(-1e15), 0x3ffa_c236_00a9_5be4),
            ("tan(1e22)", tan(1e22), 0xbffa_0f79_c1b6_b258),
            ("tan(f64::MAX)", tan(f64::MAX), 0xbf74_530c_fe72_9484),
            ("tan(f64::INFINITY)", tan(f64::INFINITY), 0x7ff8_0000_0000_0000),
            ("tan(f64::NAN)", tan(f64::NAN), 0x7ff8_0000_0000_0000),
            ("asin(0.0)", asin(0.0), 0x0000_0000_0000_0000),
            ("asin(-0.0)", asin(-0.0), 0x8000_0000_0000_0000),
            ("asin(0.5)", asin(0.5), 0x3fe0_c152_382d_7366),
            ("asin(-0.5)", asin(-0.5), 0xbfe0_c152_382d_7366),
            ("asin(1.0)", asin(1.0), 0x3ff9_21fb_5444_2d18),
            ("asin(-1.0)", asin(-1.0), 0xbff9_21fb_5444_2d18),
            ("asin(1f64.next_down())", asin(1f64.next_down()), 0x3ff9_21fb_5044_2d18),
            ("asin((-1f64).next_up())", asin((-1f64).next_up()), 0xbff9_21fb_5044_2d18),
            ("asin(1f64.next_up())", asin(1f64.next_up()), 0x7ff8_0000_0000_0000),
            ("asin((-1f64).next_down())", asin((-1f64).next_down()), 0x7ff8_0000_0000_0000),
            ("asin(f64::INFINITY)", asin(f64::INFINITY), 0x7ff8_0000_0000_0000),
            ("asin(f64::NAN)", asin(f64::NAN), 0x7ff8_0000_0000_0000),
            ("acos(0.0)", acos(0.0), 0x3ff9_21fb_5444_2d18),
            ("acos(-0.0)", acos(-0.0), 0x3ff9_21fb_5444_2d18),
            ("acos(0.5)", acos(0.5), 0x3ff0_c152_382d_7366),
            ("acos(-0.5)", acos(-0.5), 0x4000_c152_382d_7366),
            ("acos(1.0)", acos(1.0), 0x0000_0000_0000_0000),
            ("acos(-1.0)", acos(-1.0), 0x4009_21fb_5444_2d18),
            ("acos(1f64.next_down())", acos(1f64.next_down()), 0x3e50_0000_0000_0000),
            ("acos((-1f64).next_up())", acos((-1f64).next_up()), 0x4009_21fb_5244_2d18),
            ("acos(1f64.next_up())", acos(1f64.next_up()), 0x7ff8_0000_0000_0000),
            ("acos((-1f64).next_down())", acos((-1f64).next_down()), 0x7ff8_0000_0000_0000),
            ("acos(f64::INFINITY)", acos(f64::INFINITY), 0x7ff8_0000_0000_0000),
            ("acos(f64::NAN)", acos(f64::NAN), 0x7ff8_0000_0000_0000),
            ("atan(0.0)", atan(0.0), 0x0000_0000_0000_0000),
            ("atan(-0.0)", atan(-0.0), 0x8000_0000_0000_0000),
            ("atan(1.0)", atan(1.0), 0x3fe9_21fb_5444_2d18),
            ("atan(-1.0)", atan(-1.0), 0xbfe9_21fb_5444_2d18),
            ("atan(1f64.next_down())", atan(1f64.next_down()), 0x3fe9_21fb_5444_2d18),
            ("atan(1e-300)", atan(1e-300), 0x01a5_6e1f_c2f8_f359),
            ("atan(1e300)", atan(1e300), 0x3ff9_21fb_5444_2d18),
            ("atan(f64::INFINITY)", atan(f64::INFINITY), 0x3ff9_21fb_5444_2d18),
            ("atan(f64::NEG_INFINITY)", atan(f64::NEG_INFINITY), 0xbff9_21fb_5444_2d18),
            ("atan(f64::NAN)", atan(f64::NAN), 0x7ff8_0000_0000_0000),
            ("atan2(0.0, 0.0)", atan2(0.0, 0.0), 0x0000_0000_0000_0000),
            ("atan2(0.0, -0.0)", atan2(0.0, -0.0), 0x4009_21fb_5444_2d18),
            ("atan2(-0.0, 0.0)", atan2(-0.0, 0.0), 0x8000_0000_0000_0000),
            ("atan2(-0.0, -0.0)", atan2(-0.0, -0.0), 0xc009_21fb_5444_2d18),
            ("atan2(0.0, 1.0)", atan2(0.0, 1.0), 0x0000_0000_0000_0000),
            ("atan2(-0.0, 1.0)", atan2(-0.0, 1.0), 0x8000_0000_0000_0000),
            ("atan2(0.0, -1.0)", atan2(0.0, -1.0), 0x4009_21fb_5444_2d18),
            ("atan2(-0.0, -1.0)", atan2(-0.0, -1.0), 0xc009_21fb_5444_2d18),
            ("atan2(1.0, 0.0)", atan2(1.0, 0.0), 0x3ff9_21fb_5444_2d18),
            ("atan2(1.0, -0.0)", atan2(1.0, -0.0), 0x3ff9_21fb_5444_2d18),
            ("atan2(-1.0, 0.0)", atan2(-1.0, 0.0), 0xbff9_21fb_5444_2d18),
            ("atan2(-1.0, -0.0)", atan2(-1.0, -0.0), 0xbff9_21fb_5444_2d18),
            ("atan2(1e-12, 1440.0)", atan2(1e-12, 1440.0), 0x3cc9_051e_9596_a23a),
            ("atan2(-1e-12, 1440.0)", atan2(-1e-12, 1440.0), 0xbcc9_051e_9596_a23a),
            ("atan2(1e-12, -1440.0)", atan2(1e-12, -1440.0), 0x4009_21fb_5444_2d17),
            ("atan2(-1e-12, -1440.0)", atan2(-1e-12, -1440.0), 0xc009_21fb_5444_2d17),
            ("atan2(900.0, 1e-12)", atan2(900.0, 1e-12), 0x3ff9_21fb_5444_2d13),
            ("atan2(900.0, -1e-12)", atan2(900.0, -1e-12), 0x3ff9_21fb_5444_2d1e),
            ("atan2(3.0, 4.0)", atan2(3.0, 4.0), 0x3fe4_978f_a326_9ee1),
            ("atan2(-3.0, 4.0)", atan2(-3.0, 4.0), 0xbfe4_978f_a326_9ee1),
            ("atan2(3.0, -4.0)", atan2(3.0, -4.0), 0x4003_fc17_6b7a_8560),
            ("atan2(-3.0, -4.0)", atan2(-3.0, -4.0), 0xc003_fc17_6b7a_8560),
            ("atan2(f64::INFINITY, f64::NEG_INFINITY)", atan2(f64::INFINITY, f64::NEG_INFINITY), 0x4002_d97c_7f33_21d2),
            ("atan2(f64::NAN, 1.0)", atan2(f64::NAN, 1.0), 0x7ff8_0000_0000_0000),
            ("atan2(1.0, f64::NAN)", atan2(1.0, f64::NAN), 0x7ff8_0000_0000_0000),
            ("hypot(0.0, 0.0)", hypot(0.0, 0.0), 0x0000_0000_0000_0000),
            ("hypot(-0.0, -0.0)", hypot(-0.0, -0.0), 0x0000_0000_0000_0000),
            ("hypot(3.0, 4.0)", hypot(3.0, 4.0), 0x4014_0000_0000_0000),
            ("hypot(-3.0, 4.0)", hypot(-3.0, 4.0), 0x4014_0000_0000_0000),
            ("hypot(0.0, -7.25)", hypot(0.0, -7.25), 0x401d_0000_0000_0000),
            ("hypot(7.25, 0.0)", hypot(7.25, 0.0), 0x401d_0000_0000_0000),
            ("hypot(1e200, 1e-200)", hypot(1e200, 1e-200), 0x6974_e718_d7d7_625a),
            ("hypot(1440.0, 1e-9)", hypot(1440.0, 1e-9), 0x4096_8000_0000_0000),
            ("hypot(1e200, 1e200)", hypot(1e200, 1e200), 0x697d_8f98_1133_5b57),
            ("hypot(5e-324, 5e-324)", hypot(5e-324, 5e-324), 0x0000_0000_0000_0001),
            ("hypot(3e-320, 4e-320)", hypot(3e-320, 4e-320), 0x0000_0000_0000_2788),
            ("hypot(f64::MAX, f64::MAX)", hypot(f64::MAX, f64::MAX), 0x7ff0_0000_0000_0000),
            ("hypot(f64::INFINITY, f64::NAN)", hypot(f64::INFINITY, f64::NAN), 0x7ff0_0000_0000_0000),
            ("hypot(f64::NAN, 1.0)", hypot(f64::NAN, 1.0), 0x7ff8_0000_0000_0000),
            ("exp(0.0)", exp(0.0), 0x3ff0_0000_0000_0000),
            ("exp(-0.0)", exp(-0.0), 0x3ff0_0000_0000_0000),
            ("exp(1.0)", exp(1.0), 0x4005_bf0a_8b14_576a),
            ("exp(-1.0)", exp(-1.0), 0x3fd7_8b56_362c_ef38),
            ("exp(709.0)", exp(709.0), 0x7fdd_422d_2be5_dc9b),
            ("exp(710.0)", exp(710.0), 0x7ff0_0000_0000_0000),
            ("exp(-745.0)", exp(-745.0), 0x0000_0000_0000_0001),
            ("exp(-746.0)", exp(-746.0), 0x0000_0000_0000_0000),
            ("exp(f64::INFINITY)", exp(f64::INFINITY), 0x7ff0_0000_0000_0000),
            ("exp(f64::NEG_INFINITY)", exp(f64::NEG_INFINITY), 0x0000_0000_0000_0000),
            ("exp(f64::NAN)", exp(f64::NAN), 0x7ff8_0000_0000_0000),
            ("ln(1.0)", ln(1.0), 0x0000_0000_0000_0000),
            ("ln(1f64.next_up())", ln(1f64.next_up()), 0x3caf_ffff_ffff_ffff),
            ("ln(1f64.next_down())", ln(1f64.next_down()), 0xbca0_0000_0000_0000),
            ("ln(std::f64::consts::E)", ln(std::f64::consts::E), 0x3ff0_0000_0000_0000),
            ("ln(0.0)", ln(0.0), 0xfff0_0000_0000_0000),
            ("ln(-0.0)", ln(-0.0), 0xfff0_0000_0000_0000),
            ("ln(-1.0)", ln(-1.0), 0x7ff8_0000_0000_0000),
            ("ln(5e-324)", ln(5e-324), 0xc087_4385_446d_71c3),
            ("ln(f64::MAX)", ln(f64::MAX), 0x4086_2e42_fefa_39ef),
            ("ln(f64::INFINITY)", ln(f64::INFINITY), 0x7ff0_0000_0000_0000),
            ("ln(f64::NEG_INFINITY)", ln(f64::NEG_INFINITY), 0x7ff8_0000_0000_0000),
            ("ln(f64::NAN)", ln(f64::NAN), 0x7ff8_0000_0000_0000),
            ("pow(2.0, 10.0)", pow(2.0, 10.0), 0x4090_0000_0000_0000),
            ("pow(-2.0, 3.0)", pow(-2.0, 3.0), 0xc020_0000_0000_0000),
            ("pow(-2.0, 2.0)", pow(-2.0, 2.0), 0x4010_0000_0000_0000),
            ("pow(-2.0, 0.5)", pow(-2.0, 0.5), 0x7ff8_0000_0000_0000),
            ("pow(2.0, 0.5)", pow(2.0, 0.5), 0x3ff6_a09e_667f_3bcd),
            ("pow(9.0, -0.5)", pow(9.0, -0.5), 0x3fd5_5555_5555_5555),
            ("pow(0.0, 0.0)", pow(0.0, 0.0), 0x3ff0_0000_0000_0000),
            ("pow(0.0, -1.0)", pow(0.0, -1.0), 0x7ff0_0000_0000_0000),
            ("pow(-0.0, 3.0)", pow(-0.0, 3.0), 0x8000_0000_0000_0000),
            ("pow(-0.0, -3.0)", pow(-0.0, -3.0), 0xfff0_0000_0000_0000),
            ("pow(10.0, 308.0)", pow(10.0, 308.0), 0x7fe1_ccf3_85eb_c8a0),
            ("pow(10.0, 309.0)", pow(10.0, 309.0), 0x7ff0_0000_0000_0000),
            ("pow(10.0, -324.0)", pow(10.0, -324.0), 0x0000_0000_0000_0000),
            ("pow(-10.0, 309.0)", pow(-10.0, 309.0), 0xfff0_0000_0000_0000),
            ("pow(1.0, f64::NAN)", pow(1.0, f64::NAN), 0x3ff0_0000_0000_0000),
            ("pow(f64::NAN, 0.0)", pow(f64::NAN, 0.0), 0x3ff0_0000_0000_0000),
            ("pow(f64::NAN, 1.0)", pow(f64::NAN, 1.0), 0x7ff8_0000_0000_0000),
            ("pow(f64::INFINITY, -1.0)", pow(f64::INFINITY, -1.0), 0x0000_0000_0000_0000),
            ("radians(0.0)", radians(0.0), 0x0000_0000_0000_0000),
            ("radians(-0.0)", radians(-0.0), 0x8000_0000_0000_0000),
            ("radians(90.0)", radians(90.0), 0x3ff9_21fb_5444_2d18),
            ("radians(120.0)", radians(120.0), 0x4000_c152_382d_7365),
            ("radians(180.0)", radians(180.0), 0x4009_21fb_5444_2d18),
            ("radians(360.0)", radians(360.0), 0x4019_21fb_5444_2d18),
            ("radians(-90.0)", radians(-90.0), 0xbff9_21fb_5444_2d18),
            ("radians(f64::NAN)", radians(f64::NAN), 0x7ff8_0000_0000_0000),
            ("6.0 % 3.0", 6.0 % 3.0, 0x0000_0000_0000_0000),
            ("-6.0 % 3.0", -6.0 % 3.0, 0x8000_0000_0000_0000),
            ("6f64.next_up() % 3.0", 6f64.next_up() % 3.0, 0x3cd0_0000_0000_0000),
            ("6f64.next_down() % 3.0", 6f64.next_down() % 3.0, 0x4007_ffff_ffff_fffe),
            ("TAU % TAU", TAU % TAU, 0x0000_0000_0000_0000),
            ("TAU.next_up() % TAU", TAU.next_up() % TAU, 0x3cd0_0000_0000_0000),
            ("-1e-300 % TAU", -1e-300 % TAU, 0x81a5_6e1f_c2f8_f359),
            ("0.0 % TAU", 0.0 % TAU, 0x0000_0000_0000_0000),
            ("-0.0 % TAU", -0.0 % TAU, 0x8000_0000_0000_0000),
            ("6f64.rem_euclid(3.0)", 6f64.rem_euclid(3.0), 0x0000_0000_0000_0000),
            ("(-6f64).rem_euclid(3.0)", (-6f64).rem_euclid(3.0), 0x8000_0000_0000_0000),
            ("6f64.next_up().rem_euclid(3.0)", 6f64.next_up().rem_euclid(3.0), 0x3cd0_0000_0000_0000),
            ("6f64.next_down().rem_euclid(3.0)", 6f64.next_down().rem_euclid(3.0), 0x4007_ffff_ffff_fffe),
            ("TAU.rem_euclid(TAU)", TAU.rem_euclid(TAU), 0x0000_0000_0000_0000),
            ("TAU.next_up().rem_euclid(TAU)", TAU.next_up().rem_euclid(TAU), 0x3cd0_0000_0000_0000),
            ("TAU.next_down().rem_euclid(TAU)", TAU.next_down().rem_euclid(TAU), 0x4019_21fb_5444_2d17),
            ("(-TAU).rem_euclid(TAU)", (-TAU).rem_euclid(TAU), 0x8000_0000_0000_0000),
            ("(-1e-300f64).rem_euclid(TAU)", (-1e-300f64).rem_euclid(TAU), 0x4019_21fb_5444_2d18),
            ("(-1e-15f64).rem_euclid(TAU)", (-1e-15f64).rem_euclid(TAU), 0x4019_21fb_5444_2d17),
            ("0f64.rem_euclid(TAU)", 0f64.rem_euclid(TAU), 0x0000_0000_0000_0000),
            ("(-0f64).rem_euclid(TAU)", (-0f64).rem_euclid(TAU), 0x8000_0000_0000_0000),
        ];
        for (what, got, want) in vectors {
            assert_eq!(got.to_bits(), *want, "{what} gave {got:?}");
        }
    }

    /// Every function that can fail returns the one [`NAN`], whatever the
    /// bits of a not-a-number it was given.
    #[test]
    fn a_result_that_is_not_a_number_is_always_the_same_one() {
        let odd = [
            f64::NAN,
            -f64::NAN,
            f64::from_bits(0x7ff8_0000_0000_1234),
            f64::from_bits(0xfff0_0000_0000_0001),
        ];
        for n in odd {
            let of_one = [sin, cos, tan, asin, acos, atan, exp, ln, radians];
            for (k, f) in of_one.iter().enumerate() {
                assert_eq!(f(n).to_bits(), NAN.to_bits(), "function {k}");
            }
            for (k, f) in [atan2, hypot, pow].iter().enumerate() {
                assert_eq!(f(n, 2.0).to_bits(), NAN.to_bits(), "function {k}");
                assert_eq!(f(2.0, n).to_bits(), NAN.to_bits(), "function {k}");
            }
            for m in odd {
                assert_eq!(min(n, m).to_bits(), NAN.to_bits());
                assert_eq!(max(n, m).to_bits(), NAN.to_bits());
            }
            assert_eq!(clamp(n, -1.0, 1.0).to_bits(), NAN.to_bits());
        }
        let invalid = [
            sin(f64::INFINITY),
            cos(f64::NEG_INFINITY),
            tan(f64::INFINITY),
            asin(1.5),
            acos(-1.5),
            ln(-1.0),
            pow(-2.0, 0.5),
        ];
        for (k, x) in invalid.iter().enumerate() {
            assert_eq!(x.to_bits(), NAN.to_bits(), "case {k}");
        }
    }

    #[test]
    fn min_and_max_settle_ties_and_not_a_number() {
        let same = |got: f64, want: f64| assert_eq!(got.to_bits(), want.to_bits(), "{got} {want}");
        for (low, high) in [
            (1.0, 2.0),
            (-2.0, -1.0),
            (-0.0, 0.0),
            (f64::NEG_INFINITY, f64::INFINITY),
            (0.0, 5e-324),
        ] {
            for (a, b) in [(low, high), (high, low)] {
                same(min(a, b), low);
                same(max(a, b), high);
            }
        }
        for x in [0.0, -0.0, 1.5, -1.5, f64::INFINITY, f64::NEG_INFINITY] {
            // Two equal arguments, and one that is not a number.
            for y in [x, f64::NAN, -f64::NAN] {
                same(min(x, y), x);
                same(min(y, x), x);
                same(max(x, y), x);
                same(max(y, x), x);
            }
        }
    }

    #[test]
    fn clamp_returns_the_value_it_was_given_at_a_bound() {
        let same = |got: f64, want: f64| assert_eq!(got.to_bits(), want.to_bits(), "{got} {want}");
        same(clamp(3.0, 0.0, 1.0), 1.0);
        same(clamp(-3.0, 0.0, 1.0), 0.0);
        same(clamp(0.5, 0.0, 1.0), 0.5);
        same(clamp(f64::INFINITY, 0.0, 1.0), 1.0);
        for zero in [0.0, -0.0] {
            same(clamp(zero, 0.0, 1.0), zero);
            same(clamp(zero, -0.0, 1.0), zero);
            same(clamp(zero, -1.0, 0.0), zero);
            same(clamp(zero, -1.0, -0.0), zero);
        }
        for (low, high) in [(1.0, 0.0), (f64::NAN, 1.0), (0.0, f64::NAN)] {
            assert!(std::panic::catch_unwind(|| clamp(0.5, low, high)).is_err());
        }
    }

    #[test]
    fn the_version_names_this_contract() {
        assert_eq!(MATHS_VERSION, "krobots-maths-1");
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
