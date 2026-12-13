//! The bodies of `rows.rs` at `f64`.

type Scalar = f64;
const SCALAR: &str = "f64";

#[allow(
    clippy::duplicate_mod,
    reason = "the rows are compiled once per scalar"
)]
#[path = "rows.rs"]
pub(crate) mod rows;
