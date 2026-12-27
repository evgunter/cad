---
id: a-box-certifies-a-lifted-ball-whose-members-part-at-a-chart-singularitys-reading
kind: issue
title: A box certifies a ball lifted off a rod though its members' records part at a chart singularity's reading
status: closed
pr: 11855
opened: 2026-12-26
closed: 2026-12-27
priority: P2
cost: M
---

**Found by the review of PR 11685, on main too** (ε 1e-9). A full ball stands on a rod of
its radius, lifted 0.4 ε and moved aside by −0.1 to 0.1 ε, the move being the box. The
box's union certifies, and a member's record is not the witness's. The first reading at
which they part is `ChartSingularityRead::InSpan` or `OnBoundary`. The shape is the same.

**Pose:** `elbow_box box` of `probes/review-edges-end-on-the-rim/elbow_box.rs` on
`review/edges-end-on-the-rim`, 600 box rows with six members each, 28 of which certify.
This is the only one of those with a member that differs.

**Not read:** why the box leaves no reading open where two of its members read a chart's
singular point differently.

## Closed (2026-12-27)

By the cure of
`work/boxfinish/a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim.md`.
The nearest point of the rim to the pole goes round the whole rim as the ball moves aside, so its
place against the arc's ends is not every member's, while the pole is off the rim at each.

`elbow_box box` on main and on the cure, 600 rows: 32 boxes certified and 38 do, none lost; one of
them had members that differ and none has; 3 parted with nothing open and none does.
