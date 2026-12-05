---
id: a-metric-bound-meets-no-refusal-on-its-body-at-1e-12
kind: issue
title: a_metric_bound_reads_a_violation_past_a_refusal meets no refusal on its body at ε 1e-12 (refused: 0), so the row's premise is gone there
status: open
opened: 2026-12-02
priority: P2
cost: E
---

Moved here from GREEN's main-red row
(`main-red-three-embedding-suite-rows-at-1e-6-and-1e-12-on-2f92f7ad`,
closed by PR 8085). EMBED's merge lane found it on 11-30.

## Measured

At `CAD_TOLERANCE_EPS=1e-12`, `sweep`'s
`self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal`
(slow set) fails. Probe run 47049820759, main `d21a7a0eb7`:

> a refusal is met, and the walk ends after the violation: CellReceipt { candidates: 35, discharged: 4276, violated: 2553, within: 0, refused: 0, splits: 29341, outside: 165, certified: 0, by_kind: 0, abandoned: 22547 }

At 1e-12 the walk meets no refusal on this body, so the row's premise
(a violation read past a refusal) does not hold there. The default ε
and 1e-6 pass.

## Cause: the window, not bisected

Green at 1e-12 on 11-25 (45553333820, `4dc697d543`), red on 11-26
(45761344079, `cb4ff30253`). The window holds EMBEDWALK's metric and
window merges (7767, 7769, 7772, 7779, 7786, 7787) and WALKS' 7495
and 7497. A bisect was started and cancelled to save CI.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at 1e-12 on that
message.

## Owed

Give the row a body that meets a refusal at every ε, or state the row
per ε. Then lift the pin. P2: red only at 1e-12, and the row's premise
is what moved, not a wrong verdict.
