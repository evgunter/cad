//! A small root for the review's probes, so that they build without the
//! whole aggregated binary. Local to the review.
#[path = "common/beside.rs"]
pub mod beside_impl;
mod common {
    pub use super::beside_impl as beside;
}
#[path = "draft_beside.rs"]
mod draft_beside;
#[path = "draft_beside_review.rs"]
mod draft_beside_review;
