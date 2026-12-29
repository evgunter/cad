//! The two suites PR 12068 touched here, in a binary small enough to build.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
mod common;
#[path = "hollow_bodies_round_trip.rs"]
mod rows_hollow;
#[path = "shell_openings_read_back.rs"]
mod rows_openings;
