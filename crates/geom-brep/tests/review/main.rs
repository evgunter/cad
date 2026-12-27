//! Reviewer's probes (PR 11774). Not part of the change.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused)]
#[path = "../shared/mod.rs"]
mod shared;
#[path = "../a_spheroid_face_measures_its_closed_form.rs"]
mod closed;
#[path = "../a_spheroid_face_with_an_edge_aslant.rs"]
mod aslant;
mod cases;
mod probes;
