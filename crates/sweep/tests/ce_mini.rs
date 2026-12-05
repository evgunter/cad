//! MEASUREMENT ONLY: the clip-end witnesses alone.
#![allow(dead_code, unused_imports)]
mod common;
mod euler_cube_support;
mod mate2_common;
mod reversal_contract;
mod revolve_common;
mod seam_region_common;
#[path = "germ_plane_torus_chord.rs"]
mod germ_plane_torus_chord;
#[path = "germ_plane_torus_frame.rs"]
mod germ_plane_torus_frame;
#[path = "germ_circle_torus.rs"]
mod germ_circle_torus;
#[path = "mate7a_r1_probes.rs"]
mod mate7a_r1_probes;
#[path = "parallel_cylinder_join.rs"]
mod parallel_cylinder_join;
#[path = "conic_edge_curved_face.rs"]
mod conic_edge_curved_face;
#[path = "wedge_through_a_full_turn_collar.rs"]
mod wedge_through_a_full_turn_collar;
#[path = "germ_plane_torus_spiric.rs"]
mod germ_plane_torus_spiric;
#[path = "germ_interior_oval.rs"]
mod germ_interior_oval;
#[path = "self_intersection_proves_injectivity.rs"]
mod self_intersection_proves_injectivity;
#[path = "band_closed_mixed_chain_shapes.rs"]
mod band_closed_mixed_chain_shapes;
#[path = "band_mixed_corner.rs"]
mod band_mixed_corner;
#[path = "band_open_mixed_chain.rs"]
mod band_open_mixed_chain;
#[path = "band_mixed_vertex.rs"]
mod band_mixed_vertex;
#[path = "band_planar_cut_off.rs"]
mod band_planar_cut_off;
#[path = "band_planar_mitre.rs"]
mod band_planar_mitre;
#[path = "band_turn_overrun_probe.rs"]
mod band_turn_overrun_probe;
#[path = "band_turn_overrun_verdict.rs"]
mod band_turn_overrun_verdict;
#[path = "a_reflex_corner_on_a_cells_side.rs"]
mod a_reflex_corner_on_a_cells_side;
#[path = "contact11_torus_chart_l.rs"]
mod contact11_torus_chart_l;
