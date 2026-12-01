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

The certified determinant is gone. Ev's ruling on PR 7793 decides a
grazing ray as a graze first, and the review of PR 7928 settled what
decides it: the README's "Re-posing, never charging". A crossing's
parameter is the point's height above the plane over the sine of the
ray's slope to it, so a rounding of that height on in-box coordinates
moves the crossing by the rounding over the sine; the quotient's lever
is `SESSION_BOX_EXTENT / sin`, and a ray whose lever passes the run's
rounding reach `R` — `sin < box / R` — grazes the plane
(`crates/editor-core/src/resolve/pick.rs`, `ray_triangle`).

**What the graze arm answers: a miss.** The triangle is not crossed,
and the faces the ray goes into answer, or nothing. The pose reads the
plane's normal and the ray alone, so every triangle of one plane takes
one pose at one ray, whatever its size, and every labelling of a
triangle takes one pose. The residue this row names — a ray within
rounding of a plane crossing its open interior — is inside that pose,
so its miss is the ruled answer rather than a cost of a certificate.
At the default ε the graze is the slopes below about 0.0113°; at ε =
1e-6, below about 1.1e-5°; at ε = 1e-12, near the run's admission
floor, below about 11.4°. Pinned by
`a_planes_pose_is_its_slope_whatever_its_triangles_size` and
`a_floor_grazed_before_its_far_edge_does_not_answer_for_the_wall_past_it`;
`crates/viewer/tests/review_pick_r2.rs`, which measured the old
refusal, is deleted.
