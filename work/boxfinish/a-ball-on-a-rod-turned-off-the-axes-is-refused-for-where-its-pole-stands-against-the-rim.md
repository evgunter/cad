---
id: a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim
kind: issue
title: A half ball on a rod turned off the coordinate axes is refused at every width: f64 reads the pole's nearest point on the rim off rounding noise, and the box reads the pole on the rim's axis
status: closed
pr: 11855
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: M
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

## Closed (2026-12-27)

Whether a chart's singular point is on an edge is asked in one search
(`chart_singularity`'s `EDGES_THROUGH`, over `k_stats::read_candidate`), by both of its readers:
`place_on_boundary`, and `walk_loop`, which asks through it. An edge that the point is off leaves
nothing on the record, whichever reading said so. The distance to the whole carrier is read first.
Where that leaves the edge open its two ends are asked, and an end left open is an answer of its own,
which a split settles.

**What makes the drop sound**: an end is off at a box only where it is at every member. A box that is
named as far as a turn past an arc's start holds members on the copy before, inside the arc, so a gap
from an end is read on both copies (`Span::end_gap`, `Period::copies_from`). The review of the first
form of this cure found a box certified over such a member, wider than the documents' by far.

**The point, printed**: the pole stands 6.1e-17 m off the rim's axis, and `f64` read an angle of
-2.76 rad off that, inside the arc.

Driven at a half width of 1e-5, all seven frames certified in one leaf before the review's fixes, the
refused one in 560 s alone, too dear for a row. With them the refused frame and the upright one were
driven again, and certify in one leaf. The other five were not. The row is the union alone, at `f64` and over a thin box, in five
frames (`sweep`'s `a_half_ball_on_a_turned_rod_unites_by_one_record_over_a_thin_box`): on main it
parts in four of them, this one included, at the readings of the document.

**Still not looked for**: why the two oblique frames take about six times as long as the others.
