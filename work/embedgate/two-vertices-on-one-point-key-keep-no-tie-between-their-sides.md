---
id: two-vertices-on-one-point-key-keep-no-tie-between-their-sides
kind: issue
title: Tier 3 keeps no tie between the sides at two vertices that stand on one point key
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-24
---


## Finding

The at-rest question reads two vertices as one shared vertex where they stand on one point key, or where a contact record ties them (`clearance::PointTies`). Tier 3 pairs only the sides that leave one vertex (`tied_vertex_errors`, `crates/topo/src/tied_vertex.rs`), and tier 3′ the sides across a recorded pair (`ties_across`, same file). So two sides that leave two vertices on one point key along one ray keep no tie, and a reading held to one refuses.

Witness: `sweep::all a_split_through_a_wrap_edges_vertex::a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, its A ∪ B. Vertices `20v1` and `21v1` stand on one point key and the body carries no record. `20v1` holds two straight edges and `21v1` the hole's two rim arcs, each straight edge along one arc's ray. The question refuses at `20v1` (`Departure`).

The same body may still refuse with the ties kept: each straight edge also has an end outside the other wall's corner (`a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`).

## Fixed by

`tied_vertex::ties_across` reads every two vertices of a class the question reads as one (`clearance::vertex_classes`), a class with no recorded vertex too. The witness gains its one tie and still refuses, for the edges that leave outside the other wall's corner (`a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`). Of 50 tests that hold a body with such a pair, it is the only one that gains a tie (PR 10500: the fast sets of topo and sweep and 899 slow tests picked by name, counting pairs no record reaches).

A second count finds more: 215 tests, and 8 in which a body gains a tie. It ran the whole `sweep` and `topo` sets at 1e-9 with the question not asked, on PR 10699's head dbe6bf1d30e; twelve `sweep` tests stopped at 180 s, so a later body of theirs is not counted. The two counts took different sets of tests; whether that is all of the difference is not established.

Those 8 at d6d08aa5c89 with the question on, 1e-9:

| test | without the tie | with it |
|---|---|---|
| `a_boolean_tangent_to_a_holes_rim_at_a_vertex_builds_sound`, 48 results | 6 refuse | 2 refuse, both at tilt 0.4 |
| `a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, 3 results | tilt 0.4 A ∪ B refuses | the same |
| `ellipse_rims_tangent_inside_build_every_op` | the 20 unions refuse | the same |
| `review_6020_boolean_seam_poses` | 1 body refuses | the same |
| `a_boss_over_a_hole_by_pose`, `a_boss_over_a_hole_tangent_to_it_turned`, `a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair` | no body that gains a tie refuses | the same |
| `an_osculating_circle_along_an_ellipse_is_a_valid_pinch` | valid | valid |

So the tie frees four bodies, the unions at tilt 0.9. `a_boolean_tangent_to_a_steep_holes_rim_builds_sound` pins them as builds at their closed forms.
