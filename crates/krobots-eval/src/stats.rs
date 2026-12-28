//! Means and 95% intervals.
//!
//! **The independent observation is a competition seed** (council, sprint
//! 011 checkpoint 1). Gate swaps, gate pairs and opponents that share a seed
//! are never counted as separate observations: whoever calls [`Estimate::of`]
//! passes one value a seed.
//!
//! The interval is Student's t for the mean of `n` values:
//! `mean ± t(0.975, n − 1) × sqrt(Σ(x − mean)² ÷ (n(n − 1)))`. It assumes the
//! seeds are independent draws and that their mean is close to normally
//! distributed, which 32 seeds make reasonable for a margin and less so for
//! placement points, which take few values.
//!
//! The mean and the variance are exact fractions. Only the last step is
//! floating point: the variance is converted to the nearest `f64`, and then
//! one `sqrt` (correctly rounded everywhere), one multiplication by a pinned
//! constant ([`crate::student`]), one subtraction and one addition.

use crate::student::critical;
use krobots_sim::scoring::{whole, zero, Credit};

/// The `f64` nearest to `x`, ties to even, worked out in whole numbers.
/// `None` if `x` is too large or too small to be a normal `f64`.
pub fn nearest_f64(x: &Credit) -> Option<f64> {
    if *x == zero() {
        return Some(0.0);
    }
    let negative = *x < zero();
    let size = if negative { -x } else { x.clone() };
    let (n, d) = (size.numer(), size.denom());
    // Scale so that the quotient has 65 or 66 bits; the bits beyond those
    // matter only by not being zero.
    let shift = 65 - (n.bits() as i64 - d.bits() as i64);
    let (n, d) = if shift >= 0 {
        (n << shift as u64, d.clone())
    } else {
        (n.clone(), d << shift.unsigned_abs())
    };
    let quotient = &n / &d;
    let inexact = &quotient * &d != n;
    let bits = u128::try_from(quotient).ok()? | u128::from(inexact);
    // `as` rounds a whole number to the nearest f64, ties to even.
    let exponent = 1023 - shift;
    if !(1..=1900).contains(&exponent) {
        return None;
    }
    let value = bits as f64 * f64::from_bits((exponent as u64) << 52);
    Some(if negative { -value } else { value })
}

/// What one value a seed says.
#[derive(Clone, Debug, PartialEq)]
pub struct Estimate {
    /// How many seeds.
    pub n: usize,
    /// Their mean, exact; `None` for none.
    pub mean: Option<Credit>,
    /// The 95% interval's ends; `None` for fewer than two seeds.
    pub interval: Option<[f64; 2]>,
    /// Seeds with a value above zero.
    pub above: usize,
    /// Seeds with exactly zero.
    pub equal: usize,
    /// Seeds with a value below zero.
    pub below: usize,
}

impl Estimate {
    /// The estimate from one value a seed.
    pub fn of(values: &[Credit]) -> Self {
        let n = values.len();
        let count = |f: fn(&Credit) -> bool| values.iter().filter(|x| f(x)).count();
        let mean = mean(values);
        let interval = mean.as_ref().and_then(|m| {
            let t = critical(n - 1)?;
            let squares = values.iter().fold(zero(), |a, x| {
                let off = x - m;
                a + &off * &off
            });
            let variance = squares / whole((n * (n - 1)) as i64);
            let half = t * nearest_f64(&variance)?.sqrt();
            let middle = nearest_f64(m)?;
            Some([middle - half, middle + half])
        });
        Self {
            n,
            mean,
            interval,
            above: count(|x| *x > zero()),
            equal: count(|x| *x == zero()),
            below: count(|x| *x < zero()),
        }
    }
}

/// The exact mean, or `None` of nothing.
pub fn mean(values: &[Credit]) -> Option<Credit> {
    let sum = values.iter().fold(zero(), |a, x| a + x);
    (!values.is_empty()).then(|| sum / whole(values.len() as i64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_sim::scoring::ratio;

    #[test]
    fn a_fraction_becomes_the_nearest_f64() {
        // Rust's own division and parsing are correctly rounded.
        for (n, d) in [
            (1i64, 3i64),
            (-7, 3),
            (1, 1),
            (2, 3),
            (1, 10),
            (25579, 60),
            (1, 1 << 40),
        ] {
            assert_eq!(
                nearest_f64(&ratio(n, d)),
                Some(n as f64 / d as f64),
                "{n}/{d}"
            );
        }
        let big = |s: &str| s.parse::<Credit>().unwrap();
        // Ties go to even; a hair above a tie goes up.
        assert_eq!(
            nearest_f64(&big("9007199254740993")),
            Some(9007199254740992.0)
        );
        assert_eq!(
            nearest_f64(&big("9007199254740995")),
            Some(9007199254740996.0)
        );
        assert_eq!(
            nearest_f64(&big(
                "9007199254740993000000000000000000001/1000000000000000000000"
            )),
            Some(9007199254740994.0)
        );
        let long = "123456789123456789123456789/1000000007";
        // Python's correctly rounded `Fraction` division.
        assert_eq!(nearest_f64(&big(long)), Some(1.2345678825925926e17));
        assert_eq!(nearest_f64(&zero()).map(f64::to_bits), Some(0));
        assert_eq!(nearest_f64(&big(&format!("1{}", "0".repeat(400)))), None);
    }

    #[test]
    fn none_one_constant_and_varied() {
        let e = Estimate::of(&[]);
        assert_eq!((e.n, e.mean, e.interval), (0, None, None));
        let e = Estimate::of(&[ratio(5, 2)]);
        assert_eq!((e.n, e.mean, e.interval), (1, Some(ratio(5, 2)), None));
        let e = Estimate::of(&[whole(3), whole(3), whole(3)]);
        assert_eq!(e.interval, Some([3.0, 3.0]));
        assert_eq!((e.above, e.equal, e.below), (3, 0, 0));
        // 1, 2, 3, 4, 0: mean 2, squares 10, variance of the mean 10/20.
        let e = Estimate::of(&[1, 2, 3, 4, 0].map(whole));
        let half = 2.7764451051977943 * 0.5f64.sqrt();
        assert_eq!(e.mean, Some(whole(2)));
        assert_eq!(e.interval, Some([2.0 - half, 2.0 + half]));
        assert_eq!((e.above, e.equal, e.below), (4, 1, 0));
    }
}
