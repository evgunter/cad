---
id: a-chart-placement-reads-one-sign-over-a-box-and-the-other-at-its-members
kind: issue
title: A split of a turned body reads PlacementRead::ChartPlacement one way over a box and the other at a member, with nothing open
status: open
opened: 2026-12-28
priority: P2
cost: E
---


Found by the first review of PR 11970 and by a draw of that PR (2026-12-28), ε 1e-9. Main at ee765e78084 does
the same on all four poses, so it is not that PR's.

A box that moves the split's plane closes, and its record differs from a member's in the sign of
`geom_brep::PlacementRead::ChartPlacement`. Both build, by the same volumes. The profiles are turned about the `y`
axis, by the angle given in radians.

- (0, 0) (2, 0) (2, 3) (1, 3) (0, 1), by 5.5; the plane through the origin along (-1, -2, 0), moved by ±1e-13 along
  `x`: Positive and Negative. At zero width too.
- (0, 0) (2, 0) (2, 1) (1, 1) (1, 2) (0, 2), by 4; the plane through the vertex (-1.3073, 1, 1.5136), of the outer
  rim, along (0.7568, 1.5136, 0.6536), moved by ±1e-13 along `x`.
- Seeds 95 and 114 of the review's box generator (`probe/review/11970/hunt/src/boxes.rs` at bc01a577a11), 114 at zero
  width too.

At zero width the box is one member, so there it is the enclosure's own reading that differs from `f64`'s, as
where an exact zero is read to a rounding's sign. That is not traced.

## Done when

The reading is traced to the comparison that gives a sign for a zero, and the box is left open there or agrees with
its members, with one of the poses as a row.
