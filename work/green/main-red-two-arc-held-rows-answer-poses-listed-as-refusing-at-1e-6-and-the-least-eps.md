---
id: main-red-two-arc-held-rows-answer-poses-listed-as-refusing-at-1e-6-and-the-least-eps
kind: issue
title: Main red at 1e-6 and 1.37e-12: two fast rows of arc_held_rows answer six poses that their refusing list still holds
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P2
cost: E
---

Fast rows of `geom-brep`, red on main `d5627c4755` off the default ε, and
green at it (`CAD_TOLERANCE_EPS=<ε> cargo nextest run --profile ci -p
geom-brep -E 'test(arc_held_rows)'`). Both fail at
`crates/geom-brep/src/curve_pair/arc_held_rows.rs:3069`, "listed as
refusing, but answered". Every pose is at `Interval`:

| row | ε | poses that answer now | listed under |
|---|---|---|---|
| `a_line_out_through_the_anchor_vertex_meets_it` | 1e-6 | "vertex line" at 1e9, `false` and `true`, 0.3 and 5.0 | `EdgePairPose::LevelArc` |
| `a_line_through_a_point_of_an_arc_held_ellipse_meets_it` | 1.37e-12 | "line through" at 1e6 and at 1e9, `true`, 5.0 | `MeetRead::PairGap` |

**The likely cause, not bisected:** PR 11713 (a stored direction holds its
unit vector) made an `Interval` direction narrower. It took the four poses
that answered at 1e-9 off the list, and says nothing of the other two ε.

**What would close it:** take the six entries off `REFUSING`. An answer is
the better reading and the rows judge it. The list being kept by hand is
`work/oneround/the-arc-held-rows-refusals-are-a-census-kept-by-hand-in-the-test.md`.
Found on PR 11711's final checks, whose head fails with the same text.

## Closed 2026-12-27 (`oneround/arc-held-refusals`)

The six are off the list, and both rows are green at the three ε. Each pose
is answered rightly: one meeting, whose enclosure holds the point that the
row computes itself and is at most 1e-15 m wide at 1e-6 and 7.6e-13 m at
1.37e-12, and none for the twin `30ε` apart.
