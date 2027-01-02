---
id: a-faces-count-hangs-on-the-order-its-union-is-folded-in
kind: issue
title: A union across a touch has 15 faces in one fold order and 17 in the others: whether a self-touching face is one face or two hangs on the order
status: open
opened: 2026-12-28
priority: P2
---

Found by the lane on `main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop`, at ε 1e-9.

## What

A plate `(−2..2)² × 0..1`, a rod of radius 0.5 about `(0, 2.5)` that touches
its side `y = 2` along `x = 0`, and a slab across the line. Where the slab
ends between the line and the rod's far side
(`x −0.2..1, y 1..2.4, z 0.3..0.6`), all three fold orders build one volume,
each valid at tier 3′:

| order | faces | the slab's top |
|---|---|---|
| (plate + rod) + slab | 15 | one face, whose outline touches itself at `(0, 2, 0.6)`, an edge–edge record naming it |
| (plate + slab) + rod, (rod + slab) + plate | 17 | two faces that share a vertex there |

Touches that close a round do the same: three rods, each on the other two,
through one slab give 24 faces where the parts are joined first and 26 where
the slab goes on earlier; a rod between two walls, 28 and 30; a rod in
a square tube, 32 and 38.

## Why it matters

A face's count, its names and what a later selection finds hang on the
order that the union was written in.

## The question

`docs/DESIGN.md` `[topology.tiers]` has a face be one region: its cycles do
not meet, and a cycle may touch itself where a record names it. It does not
say whether a face that a touch pinches into two regions is one face or two.
Ev's answer on the bridge (`docs/DESIGN-FORK-LOG.md` row 129) is that a
solid's touch with itself keeps no topology on its line, and the point where
the line ends in a face has been read since as a record too, with no vertex
(`work/heldrecords/a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names.md`).
So whoever takes this may find that it is a question for Ev, and an `[ev]` PR.

## Done when

The three orders give one count of faces, whichever the answer is.
