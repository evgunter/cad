---
id: a-spline-walls-seam-is-read-as-the-wall-meeting-itself
kind: issue
title: A spline wall closed on itself is refused as meeting itself, at one point of its own seam
status: open
opened: 2026-12-29
priority: P1
---

## Finding

A spline wall that closes on itself, its two sides one seam, is refused as
`BoundaryMeetsItself` of the wall with itself, at chart places (0, 0) and
(1, 0): one point of the seam, "at most 0 m apart". The finding says the
place is off every edge and vertex that the two cells share. The bodies are
sound: main's question at `051c24e7fd5` embeds the first two.

Red at ε 1e-9:

- `topo edge_join::spline_face::a_vertex_on_a_smooth_seam_of_the_wall_joins`
- `topo merge_faces::spline_rows::an_edge_that_outlives_the_merge_rests_or_refuses_by_name`
- `topo::all a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name`
- `topo::all a_face_across_its_walls_seam_at_rest::a_face_across_its_walls_seam_with_a_ring_has_its_volume`

It is a wrong name and not only a wrong refusal: a definite crossing is
answered where nothing crosses.

## On main

| Main at | The first two bodies |
|---|---|
| `405b44efc9d` | refused in the same words |
| `051c24e7fd5`, after PR 10576 | embedded, 435 and 423 splits |
| `a0396423040`, after PR 10438 | the self-meeting is gone; 3v1 and 4v1 refused across their edge, `Departure` |

So PR 10576 is the cure for this row and comes with the next merge of main. The
refusal that PR 10438 brought is its own, and is mended on main. The last two
bodies were not asked there.

## What to do

Merge PR 10576, and ask the four rows again.
