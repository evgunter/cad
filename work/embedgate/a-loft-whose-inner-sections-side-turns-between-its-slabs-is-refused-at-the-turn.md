---
id: a-loft-whose-inner-sections-side-turns-between-its-slabs-is-refused-at-the-turn
kind: issue
title: A loft whose inner section's side turns between the slab below and the slab above is refused Departure at the turn
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding]
---

## Finding

**The gate would lose bodies that main builds**, and main's `clearance::embedded`
refuses them today. In a loft of three sections at v-degree 1, a side of the middle
one is where the wall below meets the wall above. Where that crease turns, the two
walls lie flat, and the loft cuts the side there into two edges. The pair is refused
at the cut, `Uncertified`, `Departure`, at the depth floor. `f64`, ε 1e-9:

| loft | whole body |
|---|---|
| a square of side 2, one of 1.2 · √2 turned by 0.2, and the first again, a unit apart | 3v1/7v1, 2,327 splits |
| the square (0,0), (2,0), (2,2), (0,2); (0.1, 0.4), (1.3, 0.3), (1.9, 1.9), (0.4, 1.8); the triangle (0.5, 1), (1.5, 1.5), (1.5, 2), its first corner taking the square's first side | 5v1/9v1, 703; 672 alone |

`a_seam_that_turns_is_two_edges::an_interior_sections_sides_turn_between_the_slabs`
builds others of the shape. They were not asked.

## What is known of the cause

Not traced to the end. In the second body the two edges are two pieces of one stored
**line**, alike number for number. In the cells that hold the cut both walls are read
by a side along both edges; beside it, by a side along one edge, or one that runs past
it.

**The line's direction decides it.** With (0.2, 0.2), (1.8, 0.2), (1.8, 1.8),
(0.2, 1.8) for the middle section, the same side turns, at x = 1.48, and is stored
with the direction (−1, 0, 0). That body is embedded at `f64` in 92 splits, and
refused at `Interval` at the same edge. The refused ones' directions are rounded,
(−0.99778…, −0.06651…, 0). So the likely cause is that a unit direction is lifted to a
bracket, and two brackets alike are not taken for one line (`one_value`,
`one_line`): the second piece is then held only to the band, or not at all. This is
from the pattern, and no print has shown it.

A graph over two pieces of one stored spline parts a seam that turns
(`injective::one_spline`). Letting it take two pieces of one line, by the same
comparison, changes nothing here: 703 and 2,327 splits still, as this cause would
have it.

## Closed 2026-12-29, as a repeat

`a-both-shared-straight-chain-one-line-only-to-a-rounding-falls-to-the-two-line-cross-product`
had the cause and the fix since 2026-12-15. A print bears it out: the two pieces store
one direction, and each lift of it is a bracket. PR 12160 does it there.
