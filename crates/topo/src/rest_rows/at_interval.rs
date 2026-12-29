//! [`super::rows`] at `Interval`.

type Scalar = geom_core::Interval;
const SCALAR: &str = "Interval";

// One file, compiled once per scalar.
#[allow(clippy::duplicate_mod)]
#[path = "rows.rs"]
mod rows;
