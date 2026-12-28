//! An `allow` cannot lift the crate's `forbid`: this must not compile under
//! clippy.

#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]

#[allow(clippy::disallowed_methods)]
fn sine(x: f64) -> f64 {
    x.sin()
}

fn main() {
    println!("{}", sine(1.0));
}
