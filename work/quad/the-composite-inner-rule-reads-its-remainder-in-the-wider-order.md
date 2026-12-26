---
id: the-composite-inner-rule-reads-its-remainder-in-the-wider-order
kind: issue
title: The trimmed lane's composite inner rule reads f_uu over a box in u with the u collapse first, which is wider
status: closed
closed: 2026-12-26
opened: 2026-12-24
priority: P2
cost: E
---


Found by the review of PR 10836 (`lathe/review-10836`, item 5).

## What

`QuotientIntegrand::column_uu_composite` (`props/quad/trimmed.rs`) reads the
outer rule's remainder with `u` a piece's box, and collapses its grids in `u`
first (`grid_slice`). A box collapsed in `u` first gives each column of the
net a width of its own, which the `v` collapse adds up. Rows collapsed in `v`
first meet the box once. PR 10836 found the exact inner rule's remainder wider
in that order, enough on one body to stop its volume at `Wall` where it had
met its target, and kept `v` first there.

It is the rule of a wall whose weight varies along the loft (the lily's leaf
among them). Both orders enclose, so nothing is wrong, but a wider remainder
costs pieces.

## Measured

On 24 drawn charts the integral of `f` over a box, read `u` first, was wider
every time, by 0.002 % to 25 %. The gain on a body is not measured.

## Owed

The remainder read `v` first, each grid once a node, as
`PolyIntegrand::uu_vectors` does, if a body shows that the pieces saved pay
for the `u` collapses that each node then takes. The value, at a point `u`,
stays as it is.

## Closed (2026-12-26): not worth it, measured

`v` first was built and read against `u` first on whole faces: the region
under the line from (0, 0.1) to (1, 0.9), rounds 0 to 5, on five charts of
the composite inner rule's rows. The width is the flux's, `v` first over `u`
first, and the lines are the grid lines collapsed (`lines_collapsed_by`).

| chart | width at rounds 0, 3, 5 | lines at rounds 0, 3, 5 |
|---|---|---|
| trough, weights both ways | 1.024, 1.002, 1.001 | 1.00, 1.20, 1.47 |
| torus quarter, a `v` knot | 1.002, 1.002, 1.002 | 1.00, 1.21, 1.47 |
| sphere octant | 1.009, 1.005, 1.005 | 1.00, 1.20, 1.47 |
| (2,3) both ways | 1.040, 1.016, 1.012 | 1.02, 1.53, 1.81 |
| (2,2) 1:6:1 along `v` | 0.847, 0.931, 0.953 | 1.00, 1.14, 1.44 |

So over the quotient `v` first is the wider order on four of the five. On the
fifth it is 5 % narrower at round 5 for 44 % more lines, where a round narrows
the width about eightfold for four times the lines at most. The order stays,
and `QuotientIntegrand::column_uu_composite` says why.
