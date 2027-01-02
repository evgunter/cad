---
id: two-wide-touch-rows-are-red-away-from-the-default-tolerance
kind: issue
title: Two rows of the wide touch go red at ε = 1e-6 and at the least ε, since their box widths are fixed numbers that suit 1e-9
status: open
opened: 2026-12-25
priority: P2
cost: E
---


`a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width` and `a_touch_that_is_no_identity_is_left_undecided_over_a_wide_box` (`crates/geom-brep/src/contact.rs`, from PR 10606) fail at `CAD_TOLERANCE_EPS=1e-6` and at `1.37e-12`. Run locally on main at `30637c0126c`, 2026-12-25.

**Cause.** Each names a width of the box at which the touch's bound stops deciding it, `1e-5` against `1e-4`, and that place moves with ε. At 1e-6 the bound still decides at ±1e-4, where the first row expects a proof and the second no answer. At 1.37e-12 it has stopped deciding at ±1e-5, where the rows expect it to decide. The reader answers rightly in both.

| row | ε | box width | the row expects | it reads |
|---|---|---|---|---|
| `a_fillets_touch_on_a_cone…` | 1e-6 | 1e-4 | true | false |
| the same | 1.37e-12 | 1e-5 | false | true |
| `a_touch_that_is_no_identity…` | 1e-6 | 1e-4 | undecided | touching |
| the same | 1.37e-12 | 1e-5 | touching | undecided, the margin in `[0, 3.7e-10]` |

**Who sees it.** The fast sets leave both rows out (hosted runs of 2026-12-25 at the three ε list neither), so only a run of the slow set at another ε does.

**Done when** the widths are written from the band, and both rows pass at the three ε.
