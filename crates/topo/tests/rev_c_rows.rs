//! The rows of PR 11074 in one small binary, for planted faults.
#![allow(dead_code, unused_imports)]
use topo::test_support as common;
#[path = "a_boolean_of_overlapping_solids.rs"]
mod a_boolean_of_overlapping_solids;
#[path = "a_doubled_line_does_not_revert.rs"]
mod a_doubled_line_does_not_revert;
#[path = "a_vertex_read_by_two_sector_passes.rs"]
mod a_vertex_read_by_two_sector_passes;
#[path = "a_vertex_through_a_declared_seat.rs"]
mod a_vertex_through_a_declared_seat;
