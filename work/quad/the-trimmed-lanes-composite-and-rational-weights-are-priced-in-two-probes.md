---
id: the-trimmed-lanes-composite-and-rational-weights-are-priced-in-two-probes
kind: issue
title: The trimmed lane's composite and rational piece weights were priced in two probes, so their ratio spreads 1.57–4.0× where one probe reads 2.2–2.5×
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Filed from PR 7881's review.

## What

`props::quad::trimmed` `w_trimmed_rational` was measured in one probe and
scaled to `w_trimmed_composite`'s table by that probe's own re-reading of
the polynomial piece. In that probe the rational piece cost 2.2–2.5× the
polynomial one at every bidegree. The re-reading spread over 593–1 392
weight a millisecond against the composite table, so the tables' own
ratio runs from 1.57× at (1, 4) to 4.0× at (5, 1). The arms' relative
round budgets carry that spread.

## Fix

Re-measure both tables (and `w_trimmed`, the exact arm's) in one probe on
one build, and state the scale once.

## A third probe: the composite inner cell (2026-12-15, PR 9339)

`w_trimmed_rational_inner`, the weight of one cell of the rational arm's
composite inner `v` rule, was measured in a third probe: rounds 5 and 6
of the iso triangle on each bidegree's curved chart with weights varying
both ways, the per-cell time fitted from the two rounds, and taken to
`w_trimmed_rational`'s scale by each bidegree's own ratio of that table's
weight to the same probe's exact-arm reading (1.7–4.8, which is this
row's spread again).

| `(p_u, p_v)` | µs / cell | weight |
|---|---|---|
| (1, 1) | 5.86 | 30 |
| (2, 1) | 6.79 | 35 |
| (3, 1) | 7.35 | 30 |
| (4, 1) | 7.91 | 30 |
| (1, 2) | 13.94 | 55 |
| (2, 2) | 16.17 | 50 |
| (3, 2) | 17.93 | 50 |
| (4, 2) | 18.64 | 50 |
| (1, 3) | 28.54 | 75 |
| (2, 3) | 32.97 | 80 |
| (3, 3) | 35.45 | 90 |
| (4, 3) | 36.43 | 85 |
| (1, 4) | 46.92 | 90 |
| (2, 4) | 59.29 | 115 |
| (3, 4) | 59.00 | 105 |
| (4, 4) | 60.51 | 120 |

The weights are not monotone in `p_u` ((2, 1) at 35 stands above (3, 1)
at 30; (2, 4) above (3, 4)): the raw times are, and the per-bidegree
scale factor is what bends them. A one-probe re-measurement should take
this table too. `INNER_INIT_PIECES = 2`, the inner cells per leg at
round 0, is untuned: it was set, not measured against the outer pieces.


## A fourth probe: the area pass's cell (2026-12-15, PR 9425)

`w_trimmed_area`, the weight of one cell of the trimmed lane's area
pass (`chord_polygon_area`), was measured in a fourth probe at load 5 to
6 (`2·(p_u + 1)·(p_v + 1)²`, its table at the claim site). PR 9425's
review re-read the census's rational (2, 1) wall at 5.3–6.0 µs a cell at
load 1 against the probe's 15.5–17, so the weight 24 prices that wall
1.5–4× above its time. A one-probe re-measurement should take this
table too.

(2026-12-24) Re-banded P2 to P3, as `the-rotational-lanes-projected-edge-weights-are-borrowed-not-measured` is: a weight that is off spends the budget unevenly, and every enclosure still holds.

## Since `quad/area-refines` (2026-12-26)

`w_trimmed_area` is gone. An area's work is priced by one rule on every spline
lane, fitted to one probe (`w_area_cell`, `w_area_hull`,
`props/quad/area_blocks.rs`), so the fourth probe above needs no
re-measurement. The other three stand.
