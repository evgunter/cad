//! Review probe of PR 11356, on its own so that it builds fast.
#![allow(dead_code, unused, clippy::all)]
#[path = "../blocks/mod.rs"]
mod blocks;
#[path = "../corpus/mod.rs"]
mod corpus;
#[path = "../fixture/mod.rs"]
mod fixture;
mod probe;
