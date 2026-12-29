---
id: a-pocket-in-a-donut-filled-again-refuses
kind: issue
title: A pocket cut in a donut by a plain block, and filled again with the piece cut out, refuses in both orders
status: open
opened: 2026-12-29
priority: P0
cost: M
refs: [a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face]
---


## What

A donut about `y` (centre circle 1.1, tube 0.4, drawn from two arcs that meet
at `y = 0`) less a block square to the axes, and united with the piece that was
cut out. Both cuts build in every pose, and the two volumes add up to the
donut's 3.47410075. No union builds. Run at ε 1e-9, with the operands `f64`:

| block | rest ∪ piece | piece ∪ rest |
|---|---|---|
| outer side: `x > 1.2`, `−0.2 < y < 0.15`, `−0.2 < z < 0.25` | pierce | carrier |
| the same on the far side: `x < −1.2` | pierce | pierce |
| top: `0.9 < x < 1.3`, `y > 0.2`, `−0.2 < z < 0.25` | pierce | carrier |
| the same on the far side: `−1.3 < x < −0.9` | pierce | pierce |
| top, a quarter round: `−0.2 < x < 0.25`, `y > 0.2`, `0.9 < z < 1.3` | pierce | carrier |
| a slab through the hole: `0.4 < z < 0.6` | pierce | pierce |
| a half: `x > 0.1` | pierce | pierce |

*pierce* is `CurvedPierceUnsupported { trim: None }`, of an edge of the first
operand and a face of the second. *carrier* is `EdgeCarrierUnsupported { site:
PlanarCrossing }`, the same way. The pockets on the outer side are bounded by
circles and spirics, and those on the top by splines and spirics.

## Cause

Not traced. `reduce.rs` says at the pierce's frontier that a spiric edge has no
arm there, and every pose above has spiric edges.

## Relation

The last two poses are planes through the hole, which
`work/splice/a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face.md`
holds open. The pockets are not in it. #12141 and #12226
each cure that cut; whether either moves the five pockets is still to be read.
A spiric edge against a plane, the `PlanarCrossing` stops above, is a unit of
its own.

## Done when

The unions above build in both orders at the donut's volume, at ε 1e-6, 1e-9
and 1.37e-12.
