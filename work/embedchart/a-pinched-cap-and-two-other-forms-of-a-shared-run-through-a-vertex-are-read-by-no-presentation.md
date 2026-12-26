---
id: a-pinched-cap-and-two-other-forms-of-a-shared-run-through-a-vertex-are-read-by-no-presentation
kind: issue
title: A face whose shared run passes straight through a vertex, two unshared walls leaving it there on the run's tangent, is read only where the run is a cylinder's closed rim
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

Left by the unit that closes
`a-hole-cut-tangent-to-its-rim-at-a-vertex-pinches-its-cap-and-wall-there-and-neither-is-read`. A cut that
touches a rim at one point leaves faces whose shared edge runs straight through the touch `V`, two other
edges leaving `V` along its tangent, one each way, bending onto the face's side. That unit reads one form,
a cylinder's wall whose shared run is its closed rim (`present_closed_line`). These are not read:

| face | shared, through `V` | leaving `V`, not shared | seen |
|---|---|---|---|
| plane, the cap | the closed rim circle | two lines | traced |
| cylinder | the section's ellipse | the closed rim circle | census corner log |
| plane | two lines on one line | the closed rim circle | census corner log |

**Why it was left.** On the gate `0df9d83fea` with PR 9967, reading the wall alone frees every refusal at the
rim in the four tests that had one. Reading the cap alone leaves 8 of `a_plane_tangent_to_a_holes_rim_…`'s 32
and 2 of `a_boolean_tangent_to_a_holes_rim_…`'s 4. No listed body is known to need a form above.

**Who would need them.** The census logs the second form in
`split_seam_vanishing_tilt::a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses`,
`an_aimed_ray_from_far_reads_a_split_side_right::the_side_readers_reach_bounds_a_section_arc_not_its_ellipse`
and `a_vertex_on_a_grazing_plane::a_far_stated_planes_section_reading_is_the_stored_planes`, and the third in
`a_grazed_rim_never_pinches::a_grazed_rim_lands_whole_or_refuses_typed`
(`probes/landing-census/raw/corners-deep.tsv` on `origin/embedgate/landing-census`). Whether any is what
refuses the body was not shown.

**The cap was probed.** `embedgate/pinched-run-probe` reads it (`PROBE_PINCH=cap`): `graph_read` finds the
join among the run's laps, widens the cell to it, and asks each line by `leaving_edge` at order two, each way
along the run.
