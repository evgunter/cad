//! The bodies of `rows.rs` at `f64`.

type Scalar = f64;
const SCALAR: &str = "f64";

// One file, compiled once per scalar.
#[allow(clippy::duplicate_mod)]
#[path = "rows.rs"]
mod rows;

/// The revolved notch's one builder, at this scalar.
use crate::revolved_notch_bodies::at_f64::rows as notch;
