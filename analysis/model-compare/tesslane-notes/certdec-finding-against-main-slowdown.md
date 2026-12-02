certificate-decides: FINDING AGAINST MAIN, as its own message. The slowdown is main's.

On `origin/main` at 985009a7b7 ALONE (detached scratch worktree, no change of this unit's, dev profile, `cargo nextest run -p mesh`, 4 cores, the test the only one running): `mesh::all lift_probes::the_spline_section_bodies_read_lifts_that_close` is past 480 s and still running as I write; I will send its final time when it ends. On this branch before the merge (main at a497926d13) it took 15.889 s; `.config/nextest.toml`'s own listing has it at 15.62 s. On the merged head it took 1,181 s and 1,177 s in two runs. Machine speed is unchanged: `d9_mesh_goldens::every_corpus_body…` takes 5.7 s before the merge, 5.5 s after, 4.5 s on main alone.

Rows measured on the merged head against the pre-merge tree (same box, same profile):
- `lift_probes::the_spline_section_bodies_read_lifts_that_close`: 15.9 s → 1,177 s (74×)
- `reach_probes::a_sphere_face_bounded_by_a_spline_section_refuses_in_the_chord_pass`: 18.6 s → 1,169 s (63×)
- `reach_probes::crossing_rods_keep_no_side_a_neighbour_can_make`: 165 s → 1,552 s (9×)
- `quadric_pair_sections::a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin` (46 s before), `a_ball_and_a_rod_against_a_donut_build_on_periodic_loops` (143 s), `a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders`: each past 33 minutes of CPU when I stopped them; `a_loop_with_no_site_takes_one_from_a_cut_in` past 15.
All of them pass where they finished; it is time, not an answer.

Three stack samples (gdb, the one busy thread), two on the merged head (the lift row and the crossing rods) and one on `origin/main` alone (the lift row), all the same path, innermost first:
`geom_brep::pcurve_cache::spline_incidence::refined::{closure#0}` (a `find` over `(f64, usize)` inside a `map` collected to `Vec<f64>`, spline_incidence.rs:1084)
← `geom_brep::curve_face::composite::walk::pieces` (walk.rs:337) ← `walk::read` (:193) ← `walk::method` (:174)
← `geom_brep::curve_face::cross::cross` (cross.rs:366) ← `geom_brep::curve_face::cross` (curve_face.rs:709)
← `geom_brep::curve_pair::on_surface::co_surface` (on_surface.rs:1377) ← `OnSurface::across` (:1152) ← `OnSurface::meet`
← `topo::region::landings::<RuledFaceRegion>` (region.rs:384) ← `region::offer` (:1039) ← `region::read_path` (:998) ← `region::walk` (:965) ← `topo::ray_walk::walk` ← `geom_core::ladder::next_rung`.
So it is body construction (a region read against a spline pcurve), reached from topo, and no frame of `mesh` is on the stack. The shape of the innermost frame (a linear `find` per element of a mapped slice) reads like a quadratic refinement, but I have not read that code and do not claim the cause.

Also from that base run, for (a): on `origin/main` alone `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` PASSES (as it must: it is this unit's standing fold red, not main's), and both `d9_mesh_goldens` rows pass. So none of the 8 reds is main's own.

For this unit I follow your ruling: the body-building rows once, detached, at ε 1e-9 only, with their times in the report.
