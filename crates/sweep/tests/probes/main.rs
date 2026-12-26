//! Review probes of the round-wall draft. Never merged.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic, dead_code, unused)]
#[path = "../draft_curved_neighbours.rs"]
mod draft_curved_neighbours;
#[path = "../draft_plane_walls.rs"]
mod draft_plane_walls;
#[path = "../draft_round_walls.rs"]
mod draft_round_walls;
#[path = "../shell8_common.rs"]
mod shell8_common;
mod common;
mod fuzz;
mod rows;
mod same;
