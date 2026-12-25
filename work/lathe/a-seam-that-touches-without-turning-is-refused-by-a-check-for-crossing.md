---
id: a-seam-that-touches-without-turning-is-refused-by-a-check-for-crossing
kind: issue
title: A union's seam that is a crease all along but tangent at one point is refused as a crossing that does not certify
status: open
opened: 2026-12-25
priority: P2
cost: M
---


A round loft stands on a round foot, leaning, and narrows or widens by as
much as it leans. Along the rim its wall and the foot's are a crease of one
sign, but for one point, where they are tangent. DESIGN
`[topology.conventions]` puts no vertex there, since the way the two faces
meet does not change. The union is refused.

- The foot: a cylinder of radius 1, z −1 to 0, its circle drawn from 0°.
- The loft: v-degree 1, circles of two half turns, radius 1 at z = 0 and
  radius 1.3 (or 0.7) at (0.3, 0, 1). The tangent point is at 180° (0°).

`union` at ε 1e-9, main `479652a58` and the branch that cuts a Boolean's seams
where they turn (`lathe/loft-exact-wall`):

| Top radius | Circles start at | Both |
|---|---|---|
| 1.3 | 0°, 45° | `EdgeUndescribed`, `Intersection`: `TransversalityTube` escalated |
| 0.7 | 0°, 45° | the same |

At 0° a vertex stands on the tangent point and the edge's crease closes there;
at 45° the point is inside an edge. The refusal is about a tube that keeps the
two surfaces crossing all along, which these do not. It says nothing of a
touch, so nobody is told what is in the way.

**What is wanted**: the seam described as what it is, or a refusal that names
the touch and where it is. The edge is a row of both walls, whose curve is
known in advance, so nothing needs it to be derived from the crossing
(`work/splice/a-smooth-seam-between-spline-walls-has-no-second-order-reading.md`
says the same of a rim that touches all along). For a body at rest the same
dip is
`work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`.
