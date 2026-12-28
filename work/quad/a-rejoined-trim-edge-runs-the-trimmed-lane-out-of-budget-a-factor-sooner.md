---
id: a-rejoined-trim-edge-runs-the-trimmed-lane-out-of-budget-a-factor-sooner
kind: issue
title: A trimmed face whose edges are rejoined into one is read on fewer pieces a round, and can run out of budget where the split one is Met
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by SECT's
`a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again`
(2026-12-24), whose chords rejoin into one edge.

## What

The trimmed lane cuts each image into the round's pieces and prices the
round at images × pieces. That is on purpose
(`the-trimmed-lanes-image-pieces-are-laid-per-image-not-per-span.md`,
closed). So one long edge is read on a quarter of the pieces, a round, of
the four edges it replaces. The rounds that make that up are priced so
that the last one may just not fit the budget.

## Measured

A lofted cylinder ∩ a torus (the unit's sweep, seed 2, pose 1, turn
1.289), ε = 1e-11. The volumes agree within their widths.

| | Images on the face | Last round | Cells | Lune pad | Volume pad | Stop |
|---|---|---|---|---|---|---|
| Chords stored cut | 4 | 9 (4096 an image) | 16 385 | 8.0e-9 | 2.7e-9 | `Met` |
| Chords stored whole | 1 | 10 (8192 an image) | 8 193 | 2.6e-8 | 8.5e-9 | `Wall` |

A loft ∪ a cone (seed 2, pose 0, turn 1.710) does the same: 3 images
become 2, both end at round 8, on 6148 and 4100 cells with lune pads of
3.7e-7 and 1.3e-6, and the volume's pad goes 1.2e-7 to 4.3e-7. Three of
the sweep's 750 results change their stop this way, all at ε = 1e-11.

The lune is what is left at both: the wall's image bends, and the pad
falls by four a round.

## What would settle it

Either say that a budget is the budget and close this, or lay the first
round's pieces by the image's bend (its lune) and not by the image, which
follows neither the edges nor the knots.
