---
id: the-dies-pip-refuses-past-ten-micrometres-on-second-order-readings
kind: issue
title: The die's pip refuses over a box wider than about ten micrometres on a corner of the die, on a carrier gap and then a closed pcurve's bound that are second order in the box
status: open
opened: 2026-12-23
priority: P2
cost: M
---


`die_pips`' first `Subtract`, over a box on the x of the die's corner
`(0, 0)`, at `Sym<Interval>` (measured in PR 10008's lane). That corner
turns the die's wall and widens its top face, and does not move the pip.
Over the pip's own slide across the face the `Subtract` takes the `f64`
record whole at ±1e-3, and
`editor-core`'s `a_flush_pair_unions_over_a_box_interval::a_dies_pip_subtracts_over_a_box_on_its_slide`
holds it there.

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

## The other variables, 2026-12-24

Each boxed alone at ε 1e-9, on PR 10008's branch at `98798d13a7`. "Whole"
is the `f64` build's record, 3563 decisions in its order and none open.

| variable | ±1e-6 | ±1e-4 | wider |
|---|---|---|---|
| the corner `(0, 0)`, x; `(1, 0)`, x | builds, parts, 4 `curve_pair_span_end_chord` open | refuses on `pcurve_closed_bound`, `7.07e-8` | |
| the corner `(0, 0)`, y; `(1, 0)`, y | builds, parts by one `CarrierRead::On`, none open | refuses on the same, `3.54e-9` | |
| the other two corners, each coordinate | builds, parts by one `CarrierRead::On`, none open | the same | |
| the die's height; the ball's two poles; the pip's height over the face | builds, parts, 8 open, first `curve_face_pose_belly_graze` | refuses, on `bool_vertex_face` or in the revolve | |
| the pip's slide along the face's x | whole | whole | ±1e-3 parts by 2, none open; ±1e-2 refuses, `ChartSingularityUndecided` at the ball's pole on an invalid margin |
| the pip's slide along the face's y | whole | whole | ±1e-3 whole; ±1e-2 refuses as x does |

A record that parts with nothing open is what E6 calls a kernel defect
(`Parted`): the box records one `CarrierRead::On` more than the `f64`
build (`a-die-corners-box-asks-one-carrier-question-more-than-the-f64-build`).

- 2026-12-26 — P3, not measured (CURVE, PR 11465): `die_pips` variable 15 and
  `die_tool` 18, 23, 26, 27 and 30 at ±1e-3 no longer part at a crest's azimuth
  over a box that reaches zero length; their one leaf stops undecided and is
  split. How much of each box then certifies, and at what depth, takes a drive
  with a budget of leaves (`what_each_variable_answers` drives one).
