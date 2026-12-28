//! A small ordered JSON value, so that every output line has its fields in
//! the order the code lists them. No JSON number is a fraction: an exact
//! amount is written as a fraction and as a rounded decimal, and an interval's
//! end as its bits and a decimal, all strings.

use krobots_sim::scoring::{show, Credit};
use std::fmt;

/// A JSON value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A whole number small enough for any JSON reader (below 2^53);
    /// larger ones go in as text.
    Int(u64),
    /// A string.
    Text(String),
    /// JSON already written: one of `krobots_run::records`' lines.
    Raw(String),
    /// An array.
    List(Vec<Json>),
    /// An object, in this order.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// An object from `(name, value)` pairs, in order.
    pub fn object<'a>(fields: impl IntoIterator<Item = (&'a str, Json)>) -> Self {
        Json::Object(
            fields
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    /// A string.
    pub fn text(s: impl Into<String>) -> Self {
        Json::Text(s.into())
    }

    /// A 64-bit word in hex, as text.
    pub fn hex(w: u64) -> Self {
        Json::Text(format!("{w:#018x}"))
    }

    /// An exact amount: its fraction in lowest terms and, for reading, three
    /// decimal places.
    pub fn credit(c: &Credit) -> Self {
        Json::object([
            ("exact", Json::text(c.to_string())),
            ("shown", Json::text(show(c, 3))),
        ])
    }

    /// An `f64`: its bits, exactly, and Rust's shortest decimal that reads
    /// back as the same number.
    pub fn float(x: f64) -> Self {
        Json::object([
            ("bits", Json::hex(x.to_bits())),
            ("shown", Json::text(format!("{x:?}"))),
        ])
    }

    /// `null` for `None`.
    pub fn option<T>(x: Option<T>, f: impl FnOnce(T) -> Json) -> Self {
        x.map_or(Json::Null, f)
    }

    /// A tick, or `null`.
    pub fn tick(t: Option<u32>) -> Self {
        Self::option(t, |t| Json::Int(u64::from(t)))
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(b) => write!(f, "{b}"),
            Json::Int(n) => write!(f, "{n}"),
            Json::Text(s) => f.write_str(&krobots_run::records::text(s)),
            Json::Raw(s) => f.write_str(s),
            Json::List(v) => {
                f.write_str("[")?;
                for (n, x) in v.iter().enumerate() {
                    write!(f, "{}{x}", if n == 0 { "" } else { "," })?;
                }
                f.write_str("]")
            }
            Json::Object(v) => {
                f.write_str("{")?;
                for (n, (k, x)) in v.iter().enumerate() {
                    let comma = if n == 0 { "" } else { "," };
                    write!(f, "{comma}{}:{x}", krobots_run::records::text(k))?;
                }
                f.write_str("}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_sim::scoring::ratio;

    #[test]
    fn values_print_in_order_and_parse() {
        let j = Json::object([
            ("z", Json::List(vec![Json::Null, Json::Bool(true)])),
            ("a", Json::credit(&ratio(-7, 3))),
            ("q\"", Json::text("line\nbreak")),
            ("n", Json::Int(5)),
        ]);
        let s = j.to_string();
        assert_eq!(
            s,
            "{\"z\":[null,true],\"a\":{\"exact\":\"-7/3\",\"shown\":\"-2.333\"},\"q\\\"\":\"line\\u000abreak\",\"n\":5}"
        );
        let v: serde_json::Value = serde_json::from_str(&s).expect("valid JSON");
        assert_eq!(v["q\""], "line\nbreak");
    }
}
