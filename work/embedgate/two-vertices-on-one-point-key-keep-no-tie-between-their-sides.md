---
id: two-vertices-on-one-point-key-keep-no-tie-between-their-sides
kind: issue
title: Tier 3 keeps no tie between the sides at two vertices that stand on one point key
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-28
---


## Finding

The at-rest question reads two vertices as one shared vertex where they stand on one point key, or where a contact record ties them (`clearance::PointTies`). Tier 3 pairs only the sides that leave one vertex (`tied_vertex_errors`, `crates/topo/src/tied_vertex.rs`), and tier 3′ the sides across a recorded pair (`ties_across`, same file). So two sides that leave two vertices on one point key along one ray keep no tie, and a reading held to one refuses.

Witness: `sweep::all a_split_through_a_wrap_edges_vertex::a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, its A ∪ B. Vertices `20v1` and `21v1` stand on one point key and the body carries no record. `20v1` holds two straight edges and `21v1` the hole's two rim arcs, each straight edge along one arc's ray. The question refuses at `20v1` (`Departure`).

The same body may still refuse with the ties kept: each straight edge also has an end outside the other wall's corner (`a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`).

## Fix

`ties_across` reads every two vertices of a class that holds a recorded one, a point-key mate among them. Let it read a class with no recorded vertex too, the distance between its vertices zero. It reaches every body with such a pair, so it wants its own census. Next to it: `a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`.

## Closed (2026-12-28)

`ties_across` reads every class of two vertices or more, a record in it or not, and two on one point key stand no distance apart. It stays in tier 3′ and is not one of tier 3's facts: two edges whose far ends a record ties close a lune, and only tier 3′ holds the records.

The census, over the whole `sweep` and `topo` sets at 1e-9 with the question not asked, on PR 10699's head dbe6bf1d30e: 215 tests build a body with two vertices on one point key, and in 8 of them a body gains a tie. Twelve `sweep` tests stopped at 180 s, so a later body of theirs is not counted.

Those 8 on the gate's d6d08aa5c89 with the question on, 1e-9 (with the tie, the seven `sweep` tests answer the same at 1e-6 and 1e-12):

| test | without the tie | with it |
|---|---|---|
| `a_boolean_tangent_to_a_holes_rim_at_a_vertex_builds_sound`, 48 results | 6 refuse | 2 refuse, both at tilt 0.4 |
| `a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, 3 results | tilt 0.4 A ∪ B refuses | the same |
| `ellipse_rims_tangent_inside_build_every_op` | the 20 unions refuse | the same |
| `review_6020_boolean_seam_poses` | 1 body refuses | the same |
| `a_boss_over_a_hole_by_pose`, `a_boss_over_a_hole_tangent_to_it_turned`, `a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair` | no body that gains a tie refuses | the same |
| `an_osculating_circle_along_an_ellipse_is_a_valid_pinch` | valid | valid |

The four freed are at tilt 0.9, pinned as builds at their closed forms by `a_boolean_tangent_to_a_steep_holes_rim_builds_sound`.

What still refuses is two faces of one plane whose rims touch at the point, where neither rim is a circle that `injective::rim_cylinder_read` reads: a straight rim (the witness above, at tilt 0.4), an ellipse inside an ellipse, and a plane's cut of a torus. `a_boss_over_a_hole_by_pose` stays red for another cause, not this row's: "aligned, one segment: A ∩ B" refuses `SecondOrder` at a seam (`tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`).
