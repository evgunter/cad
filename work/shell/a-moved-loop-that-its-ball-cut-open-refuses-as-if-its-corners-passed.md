---
id: a-moved-loop-that-its-ball-cut-open-refuses-as-if-its-corners-passed
kind: issue
title: A moved loop whose reading ball cut it open would refuse as though its corners passed each other
status: open
opened: 2026-12-29
priority: P3
cost: E
---

Found by `shell/thin-loops`, from the code; no body is known to reach it.

A moved edge's section is traced inside a ball about the edge
(`replace_face::moved_region`). Where the edge is on a long thin loop whose tip
stands outside the ball, the trace is an open curve. Between two corners either
side of the missing tip it runs backward, and a curve with no period cannot be
named on another turn (`replace_face::on_its_turn`). An edge that does not run
forward has no points of its own to size a wider ball by
(`replace_face::its_own_points`), so `replace_face::corners_in_order` refuses
`MovedCornersPass`, which would be false: the corners kept their order.

Reading such an edge again over balls of 2 and 4 times the radius was tried and
taken out. Over 605 drilled rods (15° to 90°, holes with 1 to 4 seams, walls of
0.1 to 4 mm, some tapered) each built or refused the same with it and without.

## Done when

A body that reaches it shells or refuses in true words, with a row; or it is
shown that the first ball always holds the loop's tip between two such corners.
