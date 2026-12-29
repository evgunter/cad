//! The rows of `rows.rs` at `Interval`.

type Scalar = geom_core::Interval;
const SCALAR: &str = "Interval";

// One file, compiled once per scalar, so each row is a test per scalar,
// named with it in the slow set and the gate's timings, without the bound
// list a body generic over the scalar carries to the verdict door.
#[allow(clippy::duplicate_mod)]
#[path = "rows.rs"]
pub(crate) mod rows;
