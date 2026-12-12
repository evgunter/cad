//! The bodies of `rows.rs` at `Interval`.

type Scalar = geom_core::Interval;
const SCALAR: &str = "Interval";

// One file, compiled once per scalar.
#[allow(clippy::duplicate_mod)]
#[path = "rows.rs"]
mod rows;

/// The revolved notch's one builder, at this scalar.
use crate::revolved_notch_bodies::at_interval::rows as notch;
