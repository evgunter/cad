---
id: a-slivers-normal-rounds-past-the-admission-floor
kind: issue
title: The pick reads a triangle's normal off canonical corners, and for a sliver that normal's direction rounds by about u over the sine of its corner angle, which the admission floor does not cover
status: open
opened: 2026-12-01
priority: P2
cost: E
---

Filed by `vgeom/pick-band` (PR 7928) from its review.

## Finding

`crossed` and `distance_to` (`crates/editor-core/src/resolve/pick.rs`)
read a triangle's normal as `(b − a) × (c − a)` over the corners in
`canonical()` order. For a sliver — a triangle with a corner angle `α`
near 0 or π — that cross product's direction rounds by about `u / sin α`
relative. Nothing in the admission floor (`ADMISSION_FLOOR`,
`crates/geom-core/README.md`, "Float rounding") covers that, because the
floor bounds a short chain on in-box coordinates, not a quotient by a
vanishing sine.

Where the normal is read:
- the degeneracy guard in `crossed`, `nn > 0`;
- `distance_to`'s inside test and its height above the plane, which
  every order verdict (`unordered`, the mark's tie) reads.

So a sliver's distance from a point can be off by about
`u / sin α × (the point's distance from the corner)`.

## Next step

Candidate fixes:
- the cross product of the two LONGEST edges, whose angle is the
  triangle's largest and so never small;
- or a re-pose of the distance that reads no normal.

Its priority depends on whether the tessellator emits slivers: measure
the least corner angle over the corpus meshes first.

