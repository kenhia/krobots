//! Every line marked BANNED must be refused, and no other line may be.

#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::HashMap; // BANNED
use std::collections::BTreeMap;
use std::collections::HashSet; // BANNED
use std::hash::RandomState; // BANNED

type Real = f64;

trait Angle {
    fn sine(self) -> f64;
}

impl Angle for f64 {
    fn sine(self) -> f64 {
        f64::sin(self) // BANNED
    }
}

macro_rules! tangent {
    ($x:expr) => {
        $x.tan() // BANNED
    };
}

const HALF_TURN: f64 = 180f64.to_radians(); // BANNED

#[cfg(not(debug_assertions))]
fn release_only(x: f64) -> f64 {
    x.exp() // BANNED IN RELEASE
}

#[cfg(debug_assertions)]
fn release_only(x: f64) -> f64 {
    x
}

fn main() {
    let (x, y) = (1.5f64, 2.5f64);
    let single = 1.5f32;
    let mut out = vec![
        x.sin(), // BANNED
        x.cos(), // BANNED
        x.sin_cos().0, // BANNED
        x.asin(), // BANNED
        x.acos(), // BANNED
        x.atan(), // BANNED
        x.atan2(y), // BANNED
        x.hypot(y), // BANNED
        x.powi(2), // BANNED
        x.powf(y), // BANNED
        x.ln(), // BANNED
        x.log10(), // BANNED
        x.cbrt(), // BANNED
        x.tanh(), // BANNED
        x.to_degrees(), // BANNED
        x.min(y), // BANNED
        x.max(y), // BANNED
        x.clamp(0.0, 1.0), // BANNED
        x.algebraic_add(y), // BANNED
        x.algebraic_sub(y), // BANNED
        x.algebraic_mul(y), // BANNED
        x.algebraic_div(y), // BANNED
        x.algebraic_rem(y), // BANNED
        f64::from(single.sin()), // BANNED
        f64::from(single.min(1.0)), // BANNED
        f64::from(single.max(1.0)), // BANNED
        f64::from(single.clamp(0.0, 1.0)), // BANNED
        f64::from(single.algebraic_add(1.0)), // BANNED
        f64::from(single.algebraic_sub(1.0)), // BANNED
        f64::from(single.algebraic_mul(1.0)), // BANNED
        f64::from(single.algebraic_div(1.0)), // BANNED
        f64::from(single.algebraic_rem(1.0)), // BANNED
        Real::exp(x), // BANNED
        tangent!(x),
        x.sine(),
        release_only(x),
        HALF_TURN,
        // What is left to the standard library.
        x.sqrt(),
        x.rem_euclid(y),
        x % y,
        x.floor(),
        x.ceil(),
        x.round(),
        x.abs(),
        x.copysign(y),
        x.signum(),
        x.recip(),
        f64::from(3u32.min(4)),
        f64::from(3i32.clamp(0, 1)),
    ];
    let by_name: fn(f64) -> f64 = f64::cos; // BANNED
    out.push(by_name(x));
    out.push(out.iter().copied().fold(0.0, f64::max)); // BANNED
    let hashed: HashMap<u32, u32> = HashMap::new(); // BANNED
    let set: HashSet<u32> = HashSet::new(); // BANNED
    let state = RandomState::new(); // BANNED
    let ordered: BTreeMap<u32, u32> = BTreeMap::new();
    println!("{out:?} {hashed:?} {set:?} {state:?} {ordered:?}");
}
