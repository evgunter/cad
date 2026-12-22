//! The rows of `rows.rs` at `f64`.

type Scalar = f64;
const SCALAR: &str = "f64";

// One file, compiled once per scalar, so each row is a test per scalar,
// named with it in the slow set and the gate's timings, without the bound
// list a body generic over the scalar carries to the verdict door.
#[allow(clippy::duplicate_mod)]
#[path = "rows.rs"]
pub(crate) mod rows;
