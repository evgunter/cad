---
id: a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim
kind: issue
title: A half ball on a rod turned off the coordinate axes is refused at every width: f64 reads the pole's nearest point on the rim off rounding noise, and the box reads the pole on the rim's axis
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: boxfinish/a-pole-is-read-off-the-whole-circle-first
refs: [a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame, which-conic-is-read-across-the-other-parts-a-box-from-its-members]
---

**The document.** The one of `crates/editor-core/tests/a_half_ball_on_a_rod_certifies_interval.rs`,
its datum turned about (1, 2, 3) by 1.1 rad, driven at half widths of 1e-5 and 1e-8 on PR 11794's
head at the default tolerance. Refused in the checks as parted, at the same step at both widths.
Nothing is open and nothing turned, so no split helps. Upright, turned by a right angle about x, by
0.7 about y, 0.3 about x and 1.1 about z it certifies in one leaf at both widths, and turned about
(1, -1, 0.5) by 2.5 at 1e-8 (not run at 1e-5).

**What parts.** The records agree for 4,066 steps. Then a pole of the ball is placed against the
edges of a face (`chart_singularity::nearest_on_edge`). At `f64` it leaves
`ChartSingularityRead::InSpan` twice and then `OnBoundary`; over the box, `OnBoundary` alone. Both
answer that the pole is off the edge.

**Why** (read off the record and the code; the point was not printed). The pole stands on the axis
of the ball's rim. In an oblique frame doubles put it a rounding off that axis, so `f64` names the
nearest point of the circle by the angle of the noise and reads that angle against the edge's two
ends. The box reaches the axis, so every point is equally near and it reads the one distance.
`work/ovoid/a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame.md`
has the class, counted on drawn points; this is a document that it refuses.

**A cure to try, which leaves C6 as it is**: read the distance to the nearest point of the whole
carrier first. Where it is past the band the edge is off, whichever point is nearest, and both lanes
leave the one reading. Only a carrier that passes near the point goes on to its ends. To hold: a
carrier within the band of the point whose near part lies outside the edge answers off today, and
must not start to refuse.

**Not looked for**: why the two oblique frames take about six times as long as the others.

**Done when** the seven frames certify in one leaf, with the refused one as a row.
