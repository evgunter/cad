//! Review probe: the two older spheroid suites by themselves.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
mod shared;
#[path = "a_spheroid_face_measures_its_closed_form.rs"]
mod closed;
#[path = "a_spheroid_face_with_an_edge_aslant.rs"]
mod aslant;
