---
id: an-edge-between-two-touching-walls-refuses-as-a-kernel-fault-on-its-conics-image
kind: issue
title: A short edge of a slanted cut between two walls that touch refuses the union as a kernel fault: its ellipse is one wall's own section and is no image on the other
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P0
cost: H
branch: sectarms/nurbs-cone-arm-4
---

## Pose

At ε 1e-9: a post of radius 1.0 m, `z` from −3 to 3, kept over the plane `z = 2y`,
and a stub of radius 0.5 m, `z` from −3.8e-6 to 0, inside it and touching it along
the ruling through the origin (`y` from the touch). Slopes 1 and −2, and seams at 0,
0.7 and π/2, are alike. A stub 1 m tall builds, but for seams at 0 with slope 2 or −2,
where every op refuses `CurvedPierceUnsupported`. At ε 1e-6, with the stub's height
scaled with `√ε`, the pose refuses `EdgeUndescribed`: the crossing's angle is in band.

- `A ∪ B`, `B ∪ A`, `A ∖ B`: `ResultInvalid`, one `Pcurve` finding, "the carrier's
  points are not at the cylinder's radius from its axis".
- `A ∩ B` and `B ∖ A` build with their volumes.
- With the seams at 0 and a slope of 1 or 2, the ops that take the stub first refuse
  `CurvedPierceUnsupported` instead, before this.

Main at e0dc4845915 gives the same finding for `A ∪ B` where the seams are at 0.7 or
π/2, and an odd count of crossings (`ClassificationInvariant`) for the other two. In
86,472 operations of a random set main gives it 432 times and PR 12189 698 times:
poses that had stopped earlier, at the odd count (that PR's review).

## Cause

The classification is right, and the four segments are matched right. The post's
slanted edge runs from the touch down to the stub's lower cap, 2e-6 m to the side and
less than 1e-11 m off the stub's wall. In the union it bounds the post's wall and the
stub's. Its ellipse is the section of the post's cylinder, and no curve but a ruling
lies on both.

1. `geom-brep` reads a closed conic's incidence on a cylinder over its whole turn
   (`pcurve_cache.rs`, `incidence::incident_read`), so the ellipse is a metre off the
   stub's cylinder although the edge is on it within ε.
2. With the edge's span read there instead (tried, not kept), the same half-edge
   refuses `ResidualExceeded { check: MapResidual }`: the image is derived as if the
   conic were the cylinder's own section.

## Owed

An image, on a cylinder, of a conic that is on it within ε over its span and not over
its turn; or the union's edge given a carrier that both walls hold within ε.
Then every op of the pose against its volume, both orders, three ε.

## Closed

The read of a conic on a chart gives two answers: whether the edge is there, by a bound
over its span where the turn does not show it, and whether its conic is the chart's own
curve, by the turn. A closed form asks the second, and an edge on the wall of a conic
that is not the wall's takes the general image (`crates/geom-brep/README.md`, "Which
form"). Of 21,114 random ops of touching posts, bores and blocks at three ε, 328 ended
in this fault: 326 build, and 2 end in a crossing that is not there
(`work/censusread/two-touching-walls-edges-a-few-microns-off-the-touch-are-called-a-crossing.md`).

What the pose still refuses, at a pierce or in a difference, is
`a-stub-inside-a-post-cut-on-a-slant-refuses-at-a-pierce-of-their-touching-walls`.
