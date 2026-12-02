---
id: a-span-grazing-a-faces-edge-at-slope-1e-4-is-off-it-at-one-eps-row-alone
kind: issue
title: A span leaving a face's straight edge at slope 1e-4 reads off the face at eps 1e-9 alone: the pass refuses it at 1e-6 and the stretch reading's walk holds it at its floor at 1e-12
status: open
opened: 2026-12-02
priority: P3
cost: M
---

Found by the review of PR 8039 (the stretch reading), measured on its
branch `splice/stretch-reading`. Pinned per ε in `topo`'s
`carrier_touch_rows::a_span_leaving_a_straight_edge_at_a_grazing_slope`
(the designers' fixture from PR 7887).

## Measured

On the row's lamina, a quadratic span leaving the top edge at slope `α`
in the face's plane (`y = αx + x²/2`), read whole by the off-face reading
and by the stretch reading (`carrier_touch::Walk::read_run`):

| α | ε 1e-9 | ε 1e-6 | ε 1e-12 |
|---|---|---|---|
| 1, 1e-2 | off | off | off |
| 1e-4 | off | pass refuses, `curve_pair_meet_stretch` | held at the walk's floor |
| 1e-6, 0 | pass refuses, `curve_pair_meet_stretch` | the same | the same |
| −1e-4 | pass refuses, `curve_pair_meet_window` | pass refuses, `curve_pair_meet_stretch` | held at the walk's floor |

The designers measured 1e-4 off at ε 1e-9.

## Owed

Why the same geometry reads three ways across the ε rows at slope 1e-4.
At 1e-6 the start's stretch, about `escalate/α` = 0.1 m, may reach the
span's turn, where `meet` cannot part the stretch from the rest. At
1e-12 a piece is not read down to the floor beside the edge: which piece,
and whether it is a run leaving the band of the plane there. Then decide
whether either reading should answer.
