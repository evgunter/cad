//! The probe at `geom_core::Interval`.

type Scalar = geom_core::Interval;
const SCALAR: &str = "interval";

#[allow(
    clippy::duplicate_mod,
    reason = "the probe is compiled once per scalar"
)]
#[path = "rows.rs"]
mod rows;
