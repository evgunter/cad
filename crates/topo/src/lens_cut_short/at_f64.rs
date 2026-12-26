//! The bodies of `rows.rs` at `f64`.

type Scalar = f64;
const SCALAR: &str = "f64";

// One file, compiled once per scalar.
#[allow(clippy::duplicate_mod)]
#[path = "rows.rs"]
mod rows;
