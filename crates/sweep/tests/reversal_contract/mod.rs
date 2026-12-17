//! The surface reversal's contract, `geom`'s own: one statement answers
//! `geom`'s unit rows and this crate's loft rows
//! (`vrev_acceptance_set`).
//!
//! A helper module of `tests/all.rs` rather than a `#[path]` inside the
//! suite, because a suite declares no module of its own
//! (`every_suite_file_is_aggregated`), and a `#[path]` line in `all.rs`
//! is a suite mount. The shared file names its scalar and surface types
//! through `super::`, so they are in scope here.

use geom::NurbsSurface;
use geom_core::{Bounds, Interval, Point3, Real};

#[path = "../../../geom/tests/reversal_contract/mod.rs"]
mod shared;

pub(crate) use shared::assert_reversal_contract;
