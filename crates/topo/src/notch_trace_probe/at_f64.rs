//! The probe at `f64`.

type Scalar = f64;
const SCALAR: &str = "f64";

#[allow(
    clippy::duplicate_mod,
    reason = "the probe is compiled once per scalar"
)]
#[path = "rows.rs"]
mod rows;
