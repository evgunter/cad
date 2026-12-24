//! PROBE target (joint-probes lane), not for merging: the injectivity
//! suite and the census's cylinder and torus rows, built alone.
mod common;
mod euler_cube_support;
mod mate2_common;
mod reversal_contract;
mod revolve_common;
mod seam_region_common;
#[path = "self_intersection_proves_injectivity.rs"]
mod self_intersection_proves_injectivity;
#[path = "band_open_mixed_chain.rs"]
mod band_open_mixed_chain;
#[path = "blend_value_decided_rows.rs"]
mod blend_value_decided_rows;
#[path = "blend_bore_two_rims.rs"]
mod blend_bore_two_rims;
#[path = "closed_chain_junctions.rs"]
mod closed_chain_junctions;
#[path = "review_closed_chain_junctions_r1_probes.rs"]
mod review_closed_chain_junctions_r1_probes;
#[path = "review_closed_chain_junctions_r2_probes.rs"]
mod review_closed_chain_junctions_r2_probes;
#[path = "rim_of_structural_review_probes.rs"]
mod rim_of_structural_review_probes;
#[path = "germ_plane_torus_chord.rs"]
mod germ_plane_torus_chord;
#[path = "a_cross_drilled_rod_is_embedded.rs"]
mod a_cross_drilled_rod_is_embedded;
#[path = "small_turned_parts_are_embedded.rs"]
mod small_turned_parts_are_embedded;
#[path = "joint_probes_bodies.rs"]
mod joint_probes_bodies;
#[path = "band_closed_mixed_chain_shapes.rs"]
mod band_closed_mixed_chain_shapes;
#[path = "germ_plane_torus_frame.rs"]
mod germ_plane_torus_frame;
#[path = "conic_edge_curved_face.rs"]
mod conic_edge_curved_face;
#[path = "germ_plane_torus_spiric.rs"]
mod germ_plane_torus_spiric;
#[path = "germ_interior_oval.rs"]
mod germ_interior_oval;
#[path = "mate7a_r1_probes.rs"]
mod mate7a_r1_probes;
#[path = "band_mixed_corner.rs"]
mod band_mixed_corner;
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
