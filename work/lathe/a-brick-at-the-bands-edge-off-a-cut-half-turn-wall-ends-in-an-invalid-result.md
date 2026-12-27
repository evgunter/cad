---
id: a-brick-at-the-bands-edge-off-a-cut-half-turn-wall-ends-in-an-invalid-result
kind: issue
title: A brick 0.99 zeros off a cut round loft's face ends in an invalid result where the wall is a half turn
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-brick-just-inside-the-band-off-a-cut-round-loft-ends-in-an-invalid-result]
---

Found by the merge of main into `lathe/loft-exact-wall` (PR 10996).

The round loft of `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`
kept at `x ≤ 0.3`, united with a brick whose face stands `d` zeros off the cut.
At `d` 0.9 and 0.95 it builds in both orders. At 0.99 it refuses, as it should
at the band's edge, and with the brick first the words are now worse, ε 1e-9:

| `d` | quarter walls (main) | one wall for a half turn |
|---|---|---|
| 0.99 | `Escalated` | `ResultInvalid`: `CurvedSideUnread { why: Unlifted }`, three `FitGap` |
| -0.99 | `Escalated` | `OneRecordUncertified`: the edge is not shown to be one arc (`TubeNotOneArc`, `Short`) |

The second is a typed limit with a row of its own
(`a-brick-near-the-band-off-a-cut-loft-has-an-edge-not-shown-to-be-one-arc`).
**The first is a body that was built and then failed its check**, which says to
the user that the kernel is at fault. No wrong body comes out.
At ε 1e-6 and 1.37e-12 both are `Escalated`, as on main.

The wall's joint is closed by the chart's stretch where the step lies
(`JointStep::decide`, `crates/topo/src/pcurves/decision.rs`). A half turn has
another chart than two quarters, so what closes at 0.95 and not at 0.99 differs
too. Not traced further.
