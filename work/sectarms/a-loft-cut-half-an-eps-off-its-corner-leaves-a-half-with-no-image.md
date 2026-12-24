---
id: a-loft-cut-half-an-eps-off-its-corner-leaves-a-half-with-no-image
kind: issue
title: A loft cut by a plane half an eps off its corner reaches the gate at rest with an image missing
status: open
opened: 2026-12-24
priority: P2
cost: M
---

The square loft with half-widths 1, 1.4, 1 at z = 0, 1, 2, split by the plane
with normal (1, 1, 1) through its corner (1, 1, 0), moved along that normal by
k eps. Alike at eps 1e-6, 1e-9 and 1.37e-12:

| k | degree 1 | degree 2 |
| --- | --- | --- |
| 0, ±0.25 | two halves | two halves |
| +0.5 | `ResultNotAtRest`, above | the same |
| -0.5 | the same | `Join(DescriptionUncertified { EndpointEnd })` |
| ±1 | refused before the finish, or at the join, by the geometry's own name | the same |

At half an eps the finish's findings are `Pcurve { MissingCache }` on one
half-edge and `Pcurve { Escalated }` with a margin of 1.21 eps: the vertex is
on the plane within the band, and the section edge's image ends 1.21 eps from
it. Nothing wrong is built. The gap is the name: the refusal should be the
image's certificate, in band, where it is minted, and not a missing image that
the gate finds in a finished half.

Found by the review of PR 10365.
