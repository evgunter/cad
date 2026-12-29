---
id: two-spline-walls-one-with-a-speedless-line-refuse-a-few-millimetres-apart
kind: issue
title: Two spline walls 3 mm apart, one with a line where its chart has no speed, refuse FootPointInconclusive
status: open
opened: 2026-12-28
priority: P2
cost: M
---

A spline wall whose chart runs at no speed along a line in its middle, held
3 mm over a level sheet, refuses its section
`SsiError::FootPointInconclusive { t: 0.5033, last_distance: 4.4e-9 }`. The
walls are clear of one another, so the answer is no arcs. The refusal is
typed. P2: no verb of this kernel writes such a wall, an import can.

The wall is `x = (2u − 1)³`, `y = 0.2·z²` (cubic by quadratic, controls
`x ∈ (−1, 1, −1, 1)`), whose `u` speed is zero along `u = 1/2`.

## Measured

At 1e-9, `Section::all`, as drawn and in four turned placements
(PR 11574's review and its fixes).

| gap | the wall above | the same shape at an even speed |
|---|---|---|
| 3 cm | 869 to 1,365 cells | 175 to 287 cells |
| 1 cm | 23,463 to 24,919 cells | 5,705 to 6,057 cells |
| 3 mm | `FootPointInconclusive`, every placement | 200,000 cells, `CellBudget` |

The last cell of the table is
`two-lofts-a-few-millimetres-apart-do-not-unite-and-the-gap-turns-on-how-they-stand`'s.

## Done when

The pair at 3 mm answers no arcs, with a row in more than one placement.
