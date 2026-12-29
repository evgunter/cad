//! Review probes for PR 12078 (reviewer r2): `probes` holds the reviewer's
//! own bodies; the author's cone suites ride along so that a mutant of
//! `topo` is read against them from this one binary.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]

#[path = "../common/mod.rs"]
mod common;
#[path = "../revolve_common/mod.rs"]
mod revolve_common;

#[path = "../a_plane_moved_on_a_cone_takes_its_conic.rs"]
mod a_plane_moved_on_a_cone_takes_its_conic;
#[path = "../a_plane_moved_to_a_cone_apex.rs"]
mod a_plane_moved_to_a_cone_apex;
#[path = "../a_ring_on_a_cone_face.rs"]
mod a_ring_on_a_cone_face;
#[path = "../cone_join_lane.rs"]
mod cone_join_lane;
#[path = "../germ_cone_doors.rs"]
mod germ_cone_doors;
#[path = "../reach_cone_split.rs"]
mod reach_cone_split;
#[path = "../sf2b_r2_probes.rs"]
mod sf2b_r2_probes;

mod probes;
