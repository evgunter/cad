---
id: an-edge-crossing-a-plane-exactly-at-its-spline-knot-refuses-as-unsettled
kind: issue
title: A lofted strut that crosses a plane exactly at its own interior knot refuses SplineCrossingUnsettled, Floor
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses]
---

A loft of four stations, radii (or half-widths) 1, 1.4, 1.4, 1 at
`z = 0, 1, 2, 3`, degree 2, has one interior knot, at `z = 1.5`.
`topo::subtract` and `topo::intersect` with a brick whose lower face is
`z = 1.5` refuse, round and square alike, at ε 1e-9:

```
SplineCrossingUnsettled { operand: A, edge: EdgeKey(5v1), face: FaceKey(2v1), face_of: B, why: Floor }
```

A brick from `1.5 ± 1e-7` builds both, and `topo::split` on PR 10365's branch
cuts both at 1.5. The five-station loft (1, 1.4, 1, 1.4, 1) builds at its own
knot `z = 1.5`. The strut crosses the plane there at a slope and touches
nothing, so the refusal's words (`it may touch the face, run along it, or
cross it more than once`) do not describe it.

**Not traced.** `geom_brep::roots::Unsettled::Floor` is a piece at the walk's
floor whose enclosure the band cannot decide. One reading, not checked: here
the knot, the middle of the edge's parameter and the crossing are one point,
so every bisection keeps the root on a piece's end.

Priced P2 since a cut a hair off the knot builds. Raise it if a document meets
it.
