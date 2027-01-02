//! The PR's own suites in a binary of their own (reviewer v2), so that a
//! mutant is run against them without the aggregated binary.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]
#![allow(missing_docs, unused)]

#[path = "a_plane_holding_a_conic_tangent_at_a_vertex.rs"]
mod a_plane_holding_a_conic_tangent_at_a_vertex;
#[path = "a_spheroid_is_cut_aslant_by_a_plane_face.rs"]
mod a_spheroid_is_cut_aslant_by_a_plane_face;
#[path = "a_spheroid_meets_a_plane_wherever_a_sphere_does.rs"]
mod a_spheroid_meets_a_plane_wherever_a_sphere_does;
