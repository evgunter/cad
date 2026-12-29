//! **Review 12227 r1's mutant runs** (a reviewer's probe branch, never
//! merged): each row turns one mutant on (`geom_brep::review_12227_r1`)
//! and runs one of the PR's rows under it. Red is the mutant killed.

#[test]
fn review_12227_r1_mut_cone_ruled_operation_on_frustum_rod() {
    geom_brep::review_12227_r1::set("cone-ruled-operation");
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_cone_sphere_ball_on_frustum_ball() {
    geom_brep::review_12227_r1::set("cone-sphere-ball");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_cover_as_ball_on_rod_touch() {
    geom_brep::review_12227_r1::set("cover-as-ball");
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_mut_cover_as_ball_on_rod_touch_turned() {
    geom_brep::review_12227_r1::set("cover-as-ball");
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_mut_cover_as_ball_on_frustum_ball() {
    geom_brep::review_12227_r1::set("cover-as-ball");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_cover_as_ball_on_cone_cone() {
    geom_brep::review_12227_r1::set("cover-as-ball");
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}

#[test]
fn review_12227_r1_mut_cover_as_ball_on_ball_beside_tip() {
    geom_brep::review_12227_r1::set("cover-as-ball");
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}

#[test]
fn review_12227_r1_mut_apex_regardless_on_frustum_ball() {
    geom_brep::review_12227_r1::set("apex-regardless");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_no_window_sweep_on_rod_touch() {
    geom_brep::review_12227_r1::set("no-window-sweep");
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_mut_no_window_sweep_on_rod_touch_turned() {
    geom_brep::review_12227_r1::set("no-window-sweep");
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_mut_no_window_sweep_on_frustum_ball() {
    geom_brep::review_12227_r1::set("no-window-sweep");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_no_window_sweep_on_ball_beside_tip() {
    geom_brep::review_12227_r1::set("no-window-sweep");
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}

#[test]
fn review_12227_r1_mut_march_no_window_on_frustum_rod() {
    geom_brep::review_12227_r1::set("march-no-window");
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_march_no_window_on_frustum_ball() {
    geom_brep::review_12227_r1::set("march-no-window");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_coverage_no_window_on_frustum_rod() {
    geom_brep::review_12227_r1::set("coverage-no-window");
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_coverage_no_window_on_frustum_ball() {
    geom_brep::review_12227_r1::set("coverage-no-window");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_coverage_no_window_on_two_cones_general() {
    geom_brep::review_12227_r1::set("coverage-no-window");
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}

#[test]
fn review_12227_r1_mut_node_keeps_window_on_ball_apex() {
    geom_brep::review_12227_r1::set("node-keeps-window");
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}

#[test]
fn review_12227_r1_mut_node_keeps_window_on_ball_moved_apex() {
    geom_brep::review_12227_r1::set("node-keeps-window");
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order();
}

#[test]
fn review_12227_r1_mut_node_keeps_window_on_rod_or_cone_apex() {
    geom_brep::review_12227_r1::set("node-keeps-window");
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}

#[test]
fn review_12227_r1_mut_window_both_ends_on_base_rim() {
    geom_brep::review_12227_r1::set("window-both-ends");
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}

#[test]
fn review_12227_r1_mut_ball_levers_on_ball_beside_tip() {
    geom_brep::review_12227_r1::set("ball-levers");
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}

#[test]
fn review_12227_r1_mut_ball_levers_on_rod_touch() {
    geom_brep::review_12227_r1::set("ball-levers");
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_mut_ball_levers_on_frustum_ball() {
    geom_brep::review_12227_r1::set("ball-levers");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_ball_levers_on_frustum_rod() {
    geom_brep::review_12227_r1::set("ball-levers");
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_near_end_unmoved_on_frustum_rod() {
    geom_brep::review_12227_r1::set("near-end-unmoved");
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_near_end_unmoved_on_frustum_ball() {
    geom_brep::review_12227_r1::set("near-end-unmoved");
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_mut_near_end_unmoved_on_hundredth() {
    geom_brep::review_12227_r1::set("near-end-unmoved");
    crate::review_12227_r1_probes::review_12227_r1_a_rod_through_the_apex_a_hundredth_past_the_top(
    );
}

#[test]
fn review_12227_r1_mut_near_end_unmoved_on_cone_partner() {
    geom_brep::review_12227_r1::set("near-end-unmoved");
    crate::review_12227_r1_probes::review_12227_r1_a_cone_through_a_frustums_virtual_apex();
}

// Controls: the PR's rows with no mutant, so a probe without the slow set
// runs them at any ε.

#[test]
fn review_12227_r1_ctl_rod_touch() {
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_ctl_rod_touch_turned() {
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}

#[test]
fn review_12227_r1_ctl_cone_cone() {
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}

#[test]
fn review_12227_r1_ctl_ball_apex() {
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}

#[test]
fn review_12227_r1_ctl_ball_moved_apex() {
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order();
}

#[test]
fn review_12227_r1_ctl_rod_or_cone_apex() {
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}

#[test]
fn review_12227_r1_ctl_two_cones_general() {
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}

#[test]
fn review_12227_r1_ctl_base_rim() {
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}

#[test]
fn review_12227_r1_ctl_ball_beside_tip() {
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}

#[test]
fn review_12227_r1_ctl_frustum_rod() {
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}

#[test]
fn review_12227_r1_ctl_frustum_ball() {
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
