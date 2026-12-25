---
id: the-brick-through-a-steep-elliptic-end-refuses-its-union-at-interval-at-the-least-tolerance
kind: issue
title: At 1.37e-12 a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose is red: a union off the grid refuses at a vertex at Interval
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Seen running slow rows for PR 10976 (LATHE), 2026-12-25, and red on its base
`285f08055` too, so it is not that unit's.

`sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`
at `CAD_TOLERANCE_EPS=1.37e-12`, opt-level 0 (`:772`):

```text
the brick's Union off the grid, at Interval, mirrored:
Refused(Uncertified { a: FaceKey(7v5), b: FaceKey(14v1), shared: Vertex(VertexKey(18v1)), arm: Departure })
CellReceipt { candidates: 65, discharged: 1998, violated: 0, within: 0, refused: 1, splits: 2170, .. }
```

It passes at 1e-9 and at 1e-6. Not traced. The closed
`main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64` was
the same row on the grid at f64, at a vertex alone as this is.

## Done when

The row is green at 1.37e-12, or says of this pose what is refused there.
