---
id: main-red-two-arc-held-rows-list-poses-as-refusing-that-answer-now
kind: issue
title: main red at 1e-6 and at the least epsilon: two arc_held rows list poses as refusing that answer now
status: open
opened: 2026-12-27
priority: P1
cost: E
---


Two fast rows of `geom-brep`, `curve_pair::arc_held_rows`, fail in `all_listed_met`: poses of the
`REFUSING` list are answered now. Both are green at 1e-9.

| row | ε | the poses that answer |
|---|---|---|
| `a_line_out_through_the_anchor_vertex_meets_it` | 1e-6 | `vertex line` at 1e9 m over `Interval`, listed under `EdgePairPose::LevelArc` ("the Interval arc's width enclosure reaches half a turn"); at least four |
| `a_line_through_a_point_of_an_arc_held_ellipse_meets_it` | 1.37e-12 | `line through` at 1e6 and 1e9 m over `Interval`, listed under `MeetRead::PairGap` ("not traced: refused, never wrong") |

**Main's.** The second fails on plain main 3d0747f69d2 (hosted run 52027759304). The first was seen on
an unrelated branch from main (run 52023510805) and on PR 11731, whose diff reaches neither; it was
not run on plain main. Not looked for: which merge turned them. PR 11713, which changed how a
direction is stored, is the last one to touch the file.

**Done when** the poses that answer rightly are off the list, and it is said why they answer now.
