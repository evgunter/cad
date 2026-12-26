---
id: main-red-a-spline-seams-end-in-band-refuses-as-an-unsettled-crossing
kind: issue
title: main red: a_block_an_epsilon_off_an_oblique_cut::a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed gets SplineCrossingUnsettled at 1e-9
status: open
opened: 2026-12-25
priority: P2
cost: E
---

## Finding

Found by ATTEMPTS while comparing PR 10525 with main (slow set, test
profile, a cloud box). In
`crates/sweep/tests/a_block_an_epsilon_off_an_oblique_cut.rs:179`, the
row `a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`
fails at ε = 1e-9 on plain main `8a9c9927d6` and on that branch's head
`94fd686ee5` alike:

```text
the union escalates: Err(SplineCrossingUnsettled { operand: A, edge: EdgeKey(7v1), face: FaceKey(4v1), face_of: B, why: Tangency })
```

The row asks for `BooleanError::Escalated`. The union still refuses, and
typed, but at the crossing of the seam with the block's face, and not
where the row's pose was aimed: at the seam's end, in the band of that
face. So the row no longer shows what it was written for (its red is a
panic in `Held::check`). At 1e-6 it passes, and its own doc says that it
stands down there.

Not traced: which change moved the refusal, and whether the end is still
read before the crossing refuses. No row in `work/` named the test.
