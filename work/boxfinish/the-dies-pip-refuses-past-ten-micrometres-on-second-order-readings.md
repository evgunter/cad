---
id: the-dies-pip-refuses-past-ten-micrometres-on-second-order-readings
kind: issue
title: The die's pip refuses over a box wider than about ten micrometres on its slide, on a carrier gap and then a closed pcurve's bound that are second order in the box
status: open
opened: 2026-12-23
priority: P2
cost: M
---


`die_pips`' first `Subtract`, over a box on its slide, at `Sym<Interval>`
(measured in PR 10008's lane; the row is `editor-core`
`a_flush_pair_unions_over_a_box_interval::a_dies_pip_subtracts_over_a_box_on_its_slide`,
which holds the box at the lesser of a thousand ε and a micrometre).

| ε | half-width | |
|---|---|---|
| 1e-9 | 1e-6, 3e-6 | builds |
| 1e-9 | 1e-5 | refuses on `curve_carrier_gap`, `[0, 1.118e-9]` |
| 1e-9 | 1e-4 | refuses on `pcurve_closed_bound`, `[0, 7.07e-8]` |
| 1e-12 | 1e-6 | refuses on `pcurve_closed_bound`, `[0, 7.07e-12]` |

The closed bound's end is `7.07·w²` in the last two rows, so it is second
order in the half-width `w`; the gap's is taken for second order from the
one reading (inferred). Every member's own reading is presumably zero, as
the `f64` build's is.

**Not traced:** which foot the gap is read at (a closed form's gap is read
alone, so it is either a searched foot's or a zero the budget did not
prove), and which term of the closed bound is left at second order.
