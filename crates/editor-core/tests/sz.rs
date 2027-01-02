//! Reviewer's probes: a small root over the shared helpers, so that a mutant rebuilds little.
#![allow(dead_code, unused_imports, clippy::all)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
#[path = "a_threads_size_is_a_row_of_its_table.rs"]
mod a_threads_size_is_a_row_of_its_table;
#[path = "sz_probes.rs"]
mod sz_probes;
