//! Probes of a confirming review of PR 11074, through documents: the crossed
//! bars' own rows and the review's, in one small binary.
#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod blocks;
mod corpus;
mod fixture;
#[path = "ops_over_an_overlapping_assemble.rs"]
mod ops;
#[path = "rev_c_doc_probes.rs"]
mod probes;
