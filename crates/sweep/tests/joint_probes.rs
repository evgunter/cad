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
