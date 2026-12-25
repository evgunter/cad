//! Review probes for PR 11151, as a test target of their own: the shared
//! helper trees of `tests/`, the suite under review, and the probes as a
//! child of that suite (so they read its private helpers).
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic, clippy::restriction)]

#[path = "../tests/blocks/mod.rs"]
mod blocks;
#[path = "../tests/corpus/mod.rs"]
mod corpus;
#[path = "../tests/fixture/mod.rs"]
mod fixture;

#[path = "../tests/ops_over_an_overlapping_assemble.rs"]
mod ops_over_an_overlapping_assemble;

#[path = "r1.rs"]
mod r1;
#[path = "one_solid.rs"]
mod one_solid;
