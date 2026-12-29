---
id: a-halved-block-with-a-lofts-slit-panics-the-mesher
kind: issue
title: The mesher panics on a block that a loft was cut from, cut in half across the slit the loft left in its face
status: open
opened: 2026-12-28
priority: P1
cost: M
---

The block `x` −3 to 1.4, `y` ±3, `z` −1 to 4, less the degree-1 frustum of
half-widths 1 and 1.4 at `z` 0 and 1, then the half of it at `y` ≤ 0. The body
passes the finish and holds its closed-form volume, 63.0933, and
`mesh::tessellate` at a chord tolerance of 0.01 panics at ε 1e-9, 1.37e-12
and 1e-6 (`crates/mesh/src/tessellate.rs`, the check after the join):

> side (7, 106) is an edge of 3 triangles of faces [FaceKey(4v1),
> FaceKey(10v1)] with direction balance 1, not two triangles traversing it in
> opposite directions, after the join split every side two patches had inside

So does the half of the block less the degree-2 loft of half-widths 1, 1.1 and
1.4 at `z` 0, 1 and 2. Uncut, each block refuses typed, with `Triangulation` or
`TrimLoopOrientation`, for the two chains of its slit
(`work/tesslane/a-ties-edges-are-chorded-alike-from-its-contact-records.md`).
The halves end the slit on the face's boundary. Likely the same cause, not
traced. A panic takes the caller down where a refusal does not, so it is a row
of its own. Found by the review of PR 11663, whose change lets the second cut
build.
