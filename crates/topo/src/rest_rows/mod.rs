//! The rows of the rest of an edge that meets what two faces share
//! (`docs/DESIGN.md` `[topology.tiers]`), compiled once per scalar.

mod at_f64;
mod at_interval;
pub(crate) mod neck;
