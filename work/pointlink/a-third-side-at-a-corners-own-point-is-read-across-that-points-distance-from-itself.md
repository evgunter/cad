---
id: a-third-side-at-a-corners-own-point-is-read-across-that-points-distance-from-itself
kind: issue
title: A third side leaving a corner's own stored point is read across that point's distance from itself, which over a wide box can undecide a sign
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by the delta review of PR 9853. No document is known to lose
anything by it.

A wedge's own two bounds leave one stored point and are read with no gap
(`topo::validate`'s `WedgeSide::of_one_corner`). A third side read against
them carries the gap between its ray and theirs whatever the points are. In
tier 3's pinch corners and in `splitting::section_cones`' `fusion_at` the
third side leaves the same stored point, so the true gap is zero, and what
is read is that point's distance from itself. At `f64` that is `0.0`. At
`Sym` the expression cancels. At plain `Interval` it is as wide as the
point's own enclosure, and a sign smaller than that is left undecided.

**What done is.** The two readers say that the third side leaves the wedge's
own point key, as its bounds do, and carry no gap for it; or a measurement
that no `Interval` build meets it.
