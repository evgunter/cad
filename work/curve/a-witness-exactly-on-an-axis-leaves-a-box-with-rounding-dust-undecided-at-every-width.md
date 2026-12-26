---
id: a-witness-exactly-on-an-axis-leaves-a-box-with-rounding-dust-undecided-at-every-width
kind: issue
title: A witness exactly on an axis leaves every box about it with rounding dust undecided where the cut side is read at Band::least, so the leaf splits to its budget
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by the review of PR 11465 (2026-12-26), by reading. No document is known
to reach it, and on `die_pips` and `die_tool` at ±1e-3 no variable stopped
certifying.

**The case.** A witness's direction is exactly `(0, 0)`, so its cut side is
`Zero` (`geom::Azimuth::principal`). Over a box the same direction holds
rounding dust, a few ulps about zero, however small the leaf is. At a caller's
own band that is `Zero` too and the two records agree. At `Band::least` the
band is the two least positive numbers, the dust straddles it, and the side is
undecided at every width. The leaf is split until its budget is gone.

Before PR 11465 neither the witness nor the box said anything there: the leaf
could certify, on an angle of `0` that its members did not have.

**The reader without a guard** is `Chart::uv_of`
(`crates/topo/src/chart.rs:170`), which reads
`ChartInverse::point` at `Band::least` and drops
`ChartPoint::singular`. `chart_read` (`crates/topo/src/shell.rs:4811`) walks
sampled loops through it, having decided the lever of the first point alone; a
later point on the axis has no angle, and its step from the point before means
nothing at any scalar. A part distance's seeds
(`crates/topo/src/clearance/part_distance.rs:2854`) read at `Band::least` too,
for a place only.

**Cure to weigh**: `uv_of` takes its caller's band and says `singular`, and
`chart_read` answers `Ok(None)` for a run with such a point, as it does for a
first one.
