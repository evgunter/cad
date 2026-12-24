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


## The first candidate is the wrong pair of edges (2026-12-09, re-checked against `origin/main`)

Still as described: `distance_to` and `crossed` in
`crates/editor-core/src/resolve/pick.rs` read `n = (b − a) × (c − a)`
over `canonical()`'s order, so the corner the normal is read at is
whichever sorts first by `x`.

The two LONGEST edges meet at the corner opposite the SHORTEST edge,
which is the triangle's SMALLEST angle, so that candidate would pick
the worst corner, not the best. The cross product of the edges at
corner `i` rounds by about `u · |e₁||e₂| / |e₁ × e₂| = u / sin αᵢ`, so
the best corner is the one whose two edges have the least product:
the corner opposite the longest edge (the two SHORTEST edges), whose
angle is the largest. For a needle that corner's sine is near 1; for a
cap (one angle near π) every sine is small and no choice of corner
helps, since the plane itself is ill-posed at that size. Keeping
labelling-invariance means choosing that corner as a function of the
canonical order (ties to the first), then rotating cyclically, which
keeps the normal's sign. The measurement this row asks for first is
still owed.

## From `pick-follow-ups-from-the-exact-sign-re-review`, item 4 (2026-12-24)

The `nn > 0` guard is the one f64 decision left in membership. On a
near-sliver whose f64 cross product rounds to exactly zero it can leave a
hole about `u · D` wide, so the fix here takes the guard as well as the
distance.
