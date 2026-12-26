---
id: a-partner-crossing-the-other-piece-is-vacuous-at-a-straight-corner
kind: issue
title: a_partner_on_one_edge_crossing_the_other_piece_is_never_parted asserts nothing at its straight case: the sector fixture's run is zero there, so no pair is ever parted
status: closed
opened: 2026-12-14
closed: 2026-12-23
pr: 8634
priority: P3
cost: C
---

## Finding

Found by `embedchart/collinear-chain` while pinning its crossing negative.

- `injective::presentation_rows::a_partner_on_one_edge_crossing_the_other_piece_is_never_parted` (`crates/topo/src/injective.rs`) asks the face from `+x` round to `end` against half-planes standing on its `+x` edge, for `end` in `[180.0, 180.0001, 200.0, 300.0, 350.0]`.
- At `end = 180.0` every rim of both fixtures (`sector_at_vertex_1`) lies on one line, so `Boundary::with_runs` reads each face's run from its rims as zero. A pair at a zero extent is never parted at the band (`parts`), whatever the separator. So the case asserts `!parted` of a pair nothing could part.
- Measured: with `past_read`'s guard dropped (a past side read against another), the row still passes; the sibling row with a run, `two_straight_corners_meeting_past_their_shared_edge_are_never_parted` (its fixture `straight_at_vertex_1` gives each face a vertex off the line), goes red.
- Fix: give the 180° case a face vertex off the line (`straight_at_vertex_1`), or drop it in favour of the sibling row.



## 2026-12-15: PR 9408

PR 9408 keeps the straight arm, so the evidence above about `past_read`'s guard stands. Its new vertex rule reaches this row: with a tagged piece certified unread (mutant M7), the row goes red. Which of its `end` legs goes red was not checked, so whether the 180° case still asserts nothing is open.

## 2026-12-23: closed with PR 8634

No run gates a pair's certificate, so the 180° case is no longer
undecided for want of one. The row now pins it as parted, both ways up,
with the reason, and the half-plane along that edge has its body row:
`near_run_bodies`' `an_edge_along_the_other_faces_edge_is_refused_by_the_asks_by_name`.
The fixtures' `with_runs` is `with_tier_3_read` since the same change.
