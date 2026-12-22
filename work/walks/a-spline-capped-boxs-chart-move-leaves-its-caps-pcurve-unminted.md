---
id: a-spline-capped-boxs-chart-move-leaves-its-caps-pcurve-unminted
kind: issue
title: Since the finish-completes merges, a spline-capped box's chart move validates with Pcurve Unminted on its cap at every ε
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-12
pr: 9052
branch: walks/finish-mints-gapped-faces
---

Moved here from GREEN's main-red row
(`main-red-a-spline-capped-boxs-chart-move-refuses-pcurve-unminted`,
closed by PR 8085). EMBEDWALK's `embedwalk-trimmed` lane found it on
2026-11-25.

## Measured

`sweep`'s `shell_general_door::a_spline_capped_box_moves_every_chart_onto_its_closed_form`
(`crates/sweep/tests/shell_general_door.rs`, slow set) fails at every ε.
GREEN U27's probe on main `d21a7a0eb7` (run 47049820759) read it at the
default ε and at 1e-6:

> eps 1e-9: expected only the fitted cap's quadrature refusal, got [Pcurve { finding: Unminted { face: FaceKey(1v1) } }]

The moved body's tier-3 validation now finds the cap's pcurve unminted
where the row expects only the fitted cap's quadrature refusal.

## Cause: the window, not bisected

Green in every leg of the 11-25 nightly (45553333820, `4dc697d543`).
Red in every leg of the 11-26 nightly (45761344079, `cb4ff30253`) and
since. The window holds WALKS' PR 7495 (`walks/surface-slot`) and PR
7497 (`walks/finish-completes`, the finish completing a body's pcurve
rows). This row's original filer named those two. The same finding,
`Pcurve Unminted` on a native face since 7497, is WALKS'
`main-red-the-finish-completes-merge-reds-the-spiric-reimport-and-the-seam-split-census`;
this may be one more instance of it. A bisect was started and cancelled
to save CI.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at every ε
(`pinned_red::EVERY_ROW`) on that finding.

## Owed

Say whether the moved cap's pcurve should be minted by the finish (and
mint it), or whether the row's expectation is stale. Then lift the pin.

## Closed (2026-12-12, PR 9052)

Same cause as the spiric round-trip: the test validated the offset
door's unfinished body. Through the finish (`validate_completed`) the
cap's rows are completed, and the only finding left is the expected
fitted-cap quadrature refusal. The `pinned_red` at every row is lifted.
