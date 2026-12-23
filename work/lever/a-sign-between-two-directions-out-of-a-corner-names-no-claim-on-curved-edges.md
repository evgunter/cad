---
id: a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges
kind: issue
title: A definite sign between two directions out of a corner names no claim where either edge is curved, and four rows wait on which it is
status: closed
closed: 2026-12-23
opened: 2026-12-23
priority: P1
cost: M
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

## With Ev (2026-12-23)

`[ev]` PR 9905, decisions 1 and 2, on `lever/ev-one-sided`. The two
designers agree. For the unit that builds it, from their reports
(`analysis/design-fork/lever-1223`):

- The bound from a spline edge's control hull lands with the reading: a
  spline edge at any corner needs it, not only a pair leaving together.
  Count the demos before landing (Ev's measure, PR 9374).
- Neither checked that the crossing check stays silent where two edges
  cross back before either stands past the band; that stretch is the
  corner's own.
- In `injective.rs`, a tie's `arm` does two jobs in `tied_parted`: the
  slopes read level at it and the bends' sagitta reads past the band at
  it. The part a tied vertex holds has to serve both.
- PR 8972's rule for a direction's side of a plane, and its exception for
  a foot decided outside the face, stay as approved.

**2026-12-23, Ev:** decision 1 (the one-sided claim) "sure", with a
question about the names; decision 2 "yes, good catch!". This item closes
when PR 9905 merges.

**Closed 2026-12-23.** PR 9905 merged into `oneround/ev-definite-sign`: decisions 1 and 2 approved; built by `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`.
