//! REVIEW PROBE root (never merged): the lean suite and the reviewer's
//! probes as one small binary.
#![allow(dead_code, unused_imports, clippy::all, clippy::pedantic)]
mod blocks;
mod corpus;
mod fixture;
mod wire;

#[path = "a_face_leans_against_a_pull.rs"]
mod a_face_leans_against_a_pull;
#[path = "leanprobe_attack.rs"]
mod attack;
#[path = "leanprobe_truth.rs"]
mod truth;
#[path = "leanprobe_zoo.rs"]
mod zoo;
