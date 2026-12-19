//! The bodies of `rows.rs` at `Interval`.

type Scalar = geom_core::Interval;
const SCALAR: &str = "Interval";

#[allow(
    clippy::duplicate_mod,
    reason = "the rows are compiled once per scalar"
)]
#[path = "rows.rs"]
pub(crate) mod rows;
