---
id: a-sphere-face-beside-an-off-axis-circle-is-read-by-the-pose-or-the-row-never-both
kind: issue
title: A sphere face beside an off-axis circle is read in its pose or by its stored row, never both, though each certifies cell pairs the other splits
status: closed
opened: 2026-12-03
priority: P2
cost: M
refs: [an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image]
closed: 2026-12-17
branch: embedchart/p2-triage
pr: 9544
---


## Finding

From `embedchart/sphere-split-cost`. `present` (`crates/topo/src/injective.rs`) hands `departure` one presentation of a sphere face per cell. Beside an off-axis circle that is either the stored chart's, the circle read by its projected row's enclosures alone (`Form::Row`, no value along it, so the other face's carrier signs no piece it bounds), or a pose's (`present_posed`, the circle a parallel, a `Trig` along which a carrier is read, but a side that carries no parameters, so the graph separator reads it only where it lies on its edges, `Along::under_graph`). Since `embedchart/sphere-split-cost` the pose's reading wins wherever a pose reads the cell (`by_enclosure`).

Neither dominates. `sweep`'s `self_intersection_proves_injectivity::off_axis_sphere_bodies_hold_within_a_small_walk`, dev profile at opt-level 1, splits per body:

| body | stored row only (main at `e3568f1f`) | pose where one reads (the fix) |
|---|---|---|
| head x 0.1 | 247 | 123 |
| head (0.2, 0.15) | 163 | 205 |
| small head x 0.3 | 269 | 158 |
| three balls | 351 | 298 |
| side by side | 173 | 223 |
| the triangle | 255 | 255 |
| the lens | 95 | 95 |

On two bodies the stored row certifies cells the pose splits. Both presentations are the face's part of the cell, each by its own argument, so `departure` may part a pair under either, or under the stored one for one face and the pose for the other.

## What a fix needs

`departure` asked with both presentations of a face where both read (the posed first, the stored where the posed does not part the pair), with the piece-pair rule unchanged. The cost: a second presentation and a second pass of the separators in cells that split under the first. Every arm `departure` takes after presenting would be read twice; the one-shared-vertex arm re-presents on the stored chart already and is not affected. Measure by the row above: each body at or under the smaller of its two columns.

## 2026-12-03 — more evidence from the review of PR 8108

The census door on 105 sphere tests outside the PR's file (`origin/embedchart/sphere-split-cost-review`, `measure/sphere-split-cost-review/door.txt`, split totals over every ask) finds no verdict moved. Six more tests cost more with the pose than with the stored row:

| test | stored row (before) | pose (after) |
|---|---|---|
| `tilted_sphere_pair::a_section_near_a_pole_meshes_at_every_delta` | 2688 | 3288 |
| `carved_sphere_operand::a_point_whose_antipode_is_a_face_vertex_is_read` | 577 | 625 |
| `snowman::a_plane_through_a_caps_conventional_vertex_cuts_as_elsewhere` | 2396 | 2399 |
| `snowman::a_pole_to_pole_cut_of_a_ball_wedge_builds` | 16834 | 16840 |
| `snowman::a_slab_cutting_a_cap_off_a_banded_ball_builds` | 5916 | 5934 |
| `snowman::a_slab_tilted_across_the_lens_seams_builds` | 31234 | 31354 |

The rest of the 105 cost the same or less, most of them much less (`tilted_sphere_pair::sphere_pairs_tilted_against_both_charts_build_under_every_boolean` 57890 → 21085).

The arm's trigger also misses a shape (cost only): `by_enclosure` reads the presentation's zero, so a `Form::Row` side that is not the zero is not seen. That covers a non-shared curve in `present_curved`, and the curved wall `beside_line` reads past. A face presented beside such a side keeps the stored reading where a pose might part more.

## Closed by `embedchart/p2-triage` (2026-12-17)

The row's own measure is met: every body is at or under the smaller of
its two columns. Splits from `injective` at `BUDGET`, `f64`, dev
opt-level 1 (the probe
`p2triage_probe_off_axis_sphere_splits` on `embedchart/p2-triage-measure`
`dbc79f6977`). Every body `Holds`:

| body | stored row | pose | main `bf4bee2c0d` |
|---|---|---|---|
| head x 0.1 | 247 | 123 | 85 |
| head (0.2, 0.15) | 163 | 205 | 139 |
| small head x 0.3 | 269 | 158 | 119 |
| three balls | 351 | 298 | 190 |
| side by side | 173 | 223 | 152 |
| the triangle | 255 | 255 | 87 |
| the lens | 95 | 95 | 67 |

`off_axis_sphere_bodies_hold_within_a_small_walk` passes. Not re-traced:
whether a pose still splits cells the stored row certifies, and the six
tests from PR 8108's review. What moved the counts was not bisected.
