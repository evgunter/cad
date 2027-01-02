---
id: a-groove-ending-at-a-slot-beside-a-resting-block-refuses-in-one-tool-order
kind: issue
title: A top divided by a groove's line that ends at a slot, with a block resting beside it, refuses its names in one of six tool orders
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
refs: [a-face-divided-along-a-line-by-several-parts-cites-the-last-ones-walls-only]
branch: partorder/corner-copies
---


Found by the sweep of the slits' rows. Main refuses the same order (run at
`f1f3487259e`), and the other five name alike.

One `Subtract` from `p = [0,8] × [0,6] × [0,2]` with a list of three tools:

- `j`, a groove from below on the triangle `(3,2) (1,-1) (5,-1)` in x and z, `y` in
  `[2,7]`, so that its tip lies in the top along `x = 3`;
- `e = [-1,9] × [1,2] × [1,3]`, a slot across the top, which the tip's line ends at;
- `b = [-1,4] × [2,5] × [2,4]`, which rests on the top from the slot's edge on.

In the order `j, e, b` the naming refuses: "a piece of a face held as several borders
no recorded discard between them". In that order the line first ends inside the top at
`y = 2`, the slot then divides the top at the line's end, and `b` comes last. Not
traced: which piece it is, and whether the slot's step or `b`'s loses the record.

**A simpler one, of two tools** (the slits' review): a groove on the triangle
`(2,2) (1.25,-1) (3.75,-1)` over `y` in `[-1,4]`, and a block `[2,4] × [0,3] × [2,4]`
that rests on the top with its side on the groove's line. With the groove first it
refuses "a copy of a corner held as several meets no recorded discard between them",
and with the block first it names. With the block over `y` in `[1,3]`, inside the top,
both orders name.

## Read 2026-12-26 (nothing run)

The two scenes refuse on two different readings of `Obstacles`
(`crates/editor-core/src/names/borders.rs`), so one need not cure the other.
- "a piece of a face": the pass over held faces in `emit_topo.rs`, which on a
  plane reads lost regions by shared lines and overlap (`plane_walls`). It
  refuses where a piece meets no divider and another holds the same faces, or
  shares its name.
- "a copy of a corner": `Obstacles::walls` with a `refusal`, which reads by
  shared edges and lineage (`seams`, `touches`, `bounds`) on any carrier, and
  refuses where any one copy meets no divider.

In both a loss divides only where two or more pieces border it (`dividing`). So
"loses the record" is one candidate, and a record present that borders one piece
only is the other.
