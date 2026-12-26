---
id: main-red-the-steep-elliptic-end-brick-refuses-its-union-at-the-least-eps-at-interval
kind: issue
title: Main red at eps 1.37e-12: a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose refuses its union at Interval, mirrored, off the grid
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

`sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`
fails at `CAD_TOLERANCE_EPS=1.37e-12`, the least ε, and passes at 1e-9 and
1e-6:

```text
the brick's Union off the grid, at Interval, mirrored:
Refused(Uncertified { a: FaceKey(7v5), b: FaceKey(14v1), shared: Vertex(VertexKey(18v1)), arm: Departure })
CellReceipt { candidates: 65, discharged: 1995, violated: 0, within: 0, refused: 1, splits: 2169, outside: 366, certified: 257, by_kind: 13, abandoned: 238 }
```

Seen on bare main `da474d7a6a`.

It is in the slow set, so a per-PR run doesn't show it.

`work/embedcorner/main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64.md`
(closed, PR 8433) was the same row at f64, on the grid, at ε 1e-9.
