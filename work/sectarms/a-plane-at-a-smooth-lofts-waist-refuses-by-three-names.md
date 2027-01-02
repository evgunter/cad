---
id: a-plane-at-a-smooth-lofts-waist-refuses-by-three-names
kind: issue
title: A plane at the waist of a smooth loft refuses, by three names
status: open
opened: 2026-12-28
priority: P2
cost: H
---

Split out of
`sectarms/a-plane-that-only-reaches-a-lofts-widest-or-narrowest-station-refuses`.
Lofts of degree 2 of squares or circles, stations one apart, radii 1.4 1 1.4,
and 1 1.4 1 1.4 1, split by the upright plane at 1, the least radius. The same
at eps 1e-9, 1e-6 and 1.37e-12:

| Loft | Split |
| --- | --- |
| square | `SliverSector`, margin 0, at the point where a corner edge touches the plane |
| round, through its seam | `SliverSector`, margin 0, at the seam |
| round, clear of its seams, three stations | `WallSection(Unpaired)` |
| round, clear of its seams, five stations | `WallSection(Pinched)` |

Before PR 12221 the first two refused `CrossingEscalated { Touch }`: the edge's
touch was not read. It is now, and the wall's sector there, tangent to the
plane, is what is not. The last two are as first measured.

There is material on both sides of the plane, so no reading of the body as all
on one side answers it.

- **The square loft**: the wall touches the plane along a line and bends away
  from its material, so the piece past the plane tapers to a knife edge on each
  side of the line. The analytic twin refuses `KnifeEdge`, and by the split's
  rule that is the refusal this one owes too.
- **The round loft**: the wall is a saddle there, so the section crosses itself
  at the touch. The answer is two solids that meet at a point on one side and
  one solid on the other, as at the waist of degree 1
  (`sectarms/a-plane-on-a-lofts-narrowest-ring-cannot-order-its-germs-by-bend`),
  and the section's tracer does not walk through a double point.
