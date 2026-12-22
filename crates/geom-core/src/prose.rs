//! The payload renderings a sentence formats with, so that no renderer
//! formats with `Debug` (`scripts/gates/prose-no-debug.sh`).
//!
//! A `Debug` rendering is a dump. It shows field braces, quotes and
//! type names, and it changes shape with the type's derive rather than
//! with what the sentence means. The binding asserts that a raised
//! message carries no field brace (`pncad-py`'s `typed_err`), so a
//! sentence that formats a struct-shaped payload with `Debug` panics
//! the binding at the arm meant to refuse. Each kind of payload gets
//! its own `Display` once:
//!
//! - an arena key: its type's `Display`, the slot and generation
//!   (`geom_brep::keys::write_key`);
//! - a quoted string or character: [`Quoted`];
//! - a unit enum: its own `Display`, a word per variant;
//! - a list: [`List`], each element by its `Display`;
//! - an `f64`: [`crate::Readable`];
//! - a generic scalar: [`computed`], its [`Told`] reading.

use core::fmt;

use crate::{Dimension, Notation, Real, Tell, Told};

/// **A string or a character in quotes**, escaped as Rust escapes it:
/// `"a\tb"`, `'x'`. The text `{:?}` gives a `str` or a `char`, without
/// going through `Debug`.
#[derive(Clone, Copy)]
pub struct Quoted<T>(pub T);

impl fmt::Display for Quoted<&str> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\"", self.0.escape_debug())
    }
}

impl fmt::Display for Quoted<&String> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Quoted(self.0.as_str()).fmt(f)
    }
}

impl fmt::Display for Quoted<char> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'{}'", self.0.escape_debug())
    }
}

impl fmt::Display for Quoted<&char> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Quoted(*self.0).fmt(f)
    }
}

/// **A list in brackets**, `[a, b, c]`, each element by its `Display`.
#[derive(Clone, Copy)]
pub struct List<'a, T>(pub &'a [T]);

impl<T: fmt::Display> fmt::Display for List<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, item) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            item.fmt(f)?;
        }
        f.write_str("]")
    }
}

/// **A generic scalar a sentence quotes**: its [`Told::computed`]
/// reading in the canonical notation, with its unit word. A value
/// reads as one number and an enclosure as its two ends, so an
/// `Interval` renders without a brace.
///
/// A payload converted onto [`Told`] holds this already and needs no
/// call here (`scripts/gates/told-quantity-fields.sh`).
pub fn computed<T: Real>(x: &T, dimension: Dimension) -> impl fmt::Display + use<T> {
    let told = Told::computed(x, dimension);
    fmt::from_fn(move |f| told.tell(Notation::CANONICAL, f))
}

#[cfg(test)]
mod tests {
    use super::{List, Quoted, computed};
    use crate::{Dimension, Interval};

    #[test]
    fn quoted_reads_as_rusts_escape() {
        assert_eq!(Quoted("a\tb\"c").to_string(), "\"a\\tb\\\"c\"");
        assert_eq!(Quoted('\n').to_string(), "'\\n'");
        assert_eq!(Quoted(&String::from("x")).to_string(), "\"x\"");
    }

    #[test]
    fn a_list_reads_its_elements_by_display() {
        assert_eq!(List(&[1, 2, 3]).to_string(), "[1, 2, 3]");
        assert_eq!(List::<u8>(&[]).to_string(), "[]");
        assert_eq!(List(&["a"]).to_string(), "[a]");
    }

    #[test]
    fn an_enclosure_reads_without_a_brace() {
        let x = Interval::from_bounds(1.0, 2.0);
        let text = computed(&x, Dimension::Length).to_string();
        assert!(!text.contains('{'), "{text}");
        let value = computed(&0.5_f64, Dimension::Dimensionless).to_string();
        assert_eq!(value, "0.5");
    }
}
