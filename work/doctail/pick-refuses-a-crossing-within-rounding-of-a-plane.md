---
id: pick-refuses-a-crossing-within-rounding-of-a-plane
kind: issue
title: the certified determinant refuses a crossing whose ray lies within rounding of the triangle's plane
status: closed
opened: 2026-09-16
priority: P2
cost: H
closed: 2026-11-30
---


## The finding

`ray_triangle` (`crates/editor-core/src/resolve/pick.rs`) refuses a
candidate whose Möller–Trumbore determinant does not exceed the
forward rounding-error bound of its own evaluation
(`certified_determinant`, `3 · EPSILON · Σ|e1_i|·S_i`). That is the
class the mechanism exists to refuse — a ray in or within rounding of
the triangle's plane, where the barycentrics would be rounding noise
over rounding noise — and it is also, by construction, a refusal of
any GENUINE crossing whose ray/plane angle is below the bound: the
crossing exists in exact arithmetic over the mesh's rounded corners,
and the test cannot tell where on the triangle it is.

Measured at the fix pass of
`pick-grazing-ray-answer-depends-on-candidate-order`
(`crates/viewer/tests/review_pick_r2.rs`, the wide aim over the corpus
at open and after the first edit: 441 126 rays): 20 016 candidates on
10 536 rays refused at the determinant, the best-conditioned of them
at `|det| / (|e1|·|e2|·|d|) = 4.8e-16` — about two units of roundoff
of angle. No candidate at or above `1e-12` is refused (the row
asserts it). On the aimed rays the refused candidates are axis rays
in, or within rounding of, the plane of a planar face's triangle
through a vertex or edge the neighbouring, non-coplanar triangles
answer; the answered-at-the-vertex count (141 094 of the 441 126) is
pinned by the row.

The residue: a ray whose angle to a triangle's plane is genuinely
below ~2u and which crosses that triangle in its open interior, where
no neighbour shares the point, answers the next face behind or a
miss. No corpus ray of either aim is in that class; a synthetic one
is a ray at angle 1e-17 through the middle of an isolated triangle.
The shape of a fix, if the class is ever worth its cost, is an exact
or extended-precision fallback for the uncertified candidates only —
never a widened bound, which moves the tie behaviour the
`index_memo` rows pin.

## Re-banded P0 → P2 (2026-09-29, EDIT orchestrator)

The residue is a ray within about 2u of a triangle's plane crossing
its open interior. No corpus ray is in that class; the witness is
synthetic. That makes it an interval and error propagation question
(P2), not a live wrong answer on normal geometry. The fix shape the
row names, an exact fallback for uncertified candidates only, is
unchanged.

## Closed by `vgeom/pick-band` (PR 7928, 2026-12-01)

The certified determinant is gone, and **a graze is met, not missed**.
The pick has no graze (`crates/editor-core/src/resolve/pick.rs`, module
docs and `crossed`): whether a ray meets a triangle is the ray's side of
each edge, at any slope. Where it meets it is a point of the triangle,
a convex combination of the corners weighted by those same edge
orientations, with the parameter read off that point.

A shallow slope slides the crossing along the ray, inside its plane. So
the point's distance from that plane — what every order verdict reads —
keeps the rounding of its height, and the slope changes only which
crossings tie through the band. The one ray that crosses nothing is one
lying exactly in the triangle's plane (all three orientations zero):
an edge-on triangle covers no pixel, and its edges and neighbours
answer.

The residue this row names, a ray within rounding of a plane crossing
its open interior, is therefore answered by that face. Pinned by:
- `every_slope_crosses_a_planar_face_whatever_its_triangles_size`;
- `a_shallow_crossing_is_a_point_of_its_triangle`;
- `a_floor_met_before_its_far_edge_answers_in_front_of_the_wall_past_it`;
- `pick3_early_out::a_face_seen_at_six_degrees_is_picked`;
- `pick3_early_out::twins_tie_at_every_slope`.

What remains near a face's unshared edge is the edge test's own pole,
filed as `work/vgeom/a-face-past-a-free-edge-can-answer-for-it-at-a-shallow-slope.md`.
`crates/viewer/tests/review_pick_r2.rs`, which measured the old refusal,
is deleted.
