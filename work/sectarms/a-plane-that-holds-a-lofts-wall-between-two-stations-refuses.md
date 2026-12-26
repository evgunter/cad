---
id: a-plane-that-holds-a-lofts-wall-between-two-stations-refuses
kind: issue
title: A plane that holds a loft's wall flat between two stations refuses the split as a sliver sector
status: open
opened: 2026-12-25
priority: P1
cost: M
---

A square loft of degree 1 with half-widths 1.4, 1, 1.3, 1, 1.2 at z = 0 to 4,
split by the plane through (1, 0, 1) of normal (1, 0, -0.3). The wall x > 0
runs from x = 1 at z = 1 to x = 1.3 at z = 2, which is the plane's own slope:
the plane holds the wall whole between those two stations. The split refuses
`Reduce(SliverSector { .. })`, a margin of -6e-17, in band, at eps 1e-6, 1e-9
and 1e-12, on main (`98505a87c`) and on the head of PR 10752 alike.

The plane of normal (1, 0, 0.3) through the same point, which holds the ring at
z = 1 and none of the wall, splits: 4.113333 in two solids and 17.193333 in one.

Related, and maybe the same reader:
[a plane that holds a spline edge](a-plane-that-holds-a-spline-edge-is-not-read-as-holding-it.md),
whose second stage refuses as a sliver sector of margin 0. Not traced.
