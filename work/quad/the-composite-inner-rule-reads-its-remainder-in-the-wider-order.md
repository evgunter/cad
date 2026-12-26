---
id: the-composite-inner-rule-reads-its-remainder-in-the-wider-order
kind: issue
title: The trimmed lane's composite inner rule reads f_uu over a box in u with the u collapse first, which is wider
status: open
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
