---
id: a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges
kind: issue
title: A definite sign between two directions out of a corner names no claim where either edge is curved, and four rows wait on which it is
status: open
opened: 2026-12-23
priority: P1
cost: M
design: true
---


## The question

`crates/geom-core/README.md`, "Levers and extents" (on PR 7948's branch),
says a verdict over an extent is one of three claims, each held with what
proves it. Its "*Two directions*" bullet says a verdict on the turn between
two directions out of one point is levered at the lesser of the two far
distances, read from below and from above, and names no claim. On straight
edges the reading is a point's stand-off, so it is `SomeNonzero`. On a
curved edge the far distance from below is a chord to a point off the
tangent ray, so the tilt times it is no point's stand-off, and a definite
sign read there can be false.

To settle, as one design:

- what a definite sign between two directions out of a corner claims where
  either edge is curved, and what proves it;
- which reading, over which extent, a pinch, a cone's corner and two
  overlapping corners are each owed;
- whether a dihedral along a curved edge (README "Open", first item) is
  the same question.

The false signs measured so far, each on a body, are in
`a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`.

## What waits on it

`a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`,
`sector-bounds-pack-a-direction-and-its-lever-into-one-vector`,
`the-bound-side-reading-takes-the-departure-record`,
`two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units`.
