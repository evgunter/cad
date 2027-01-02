---
id: a-groove-that-reaches-a-pockets-floor-refuses-its-names
kind: issue
title: An intersect with a groove from below that just reaches a pocket's floor refuses its names as a kernel bug, in both orders
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
---

## What a user meets

A block with a pocket, intersected with a block that has a V notch from below
whose tip just touches the pocket's floor and runs past the pocket on both
sides. The names refuse in both orders: "name emission found a kernel bug ... a
crossing's edge has no piece the boolean classified at the crossing".

- The block `[0,8] × [0,6] × [0,3]` less the pocket `[1,7] × [1,5] × [1,4]`.
- The notched block, over `y` in `[-1,7]`, on the polygon in x and z
  `(-1,-1) (2,-1) (3,1) (4,-1) (9,-1) (9,5) (-1,5)`.

Split off `an-intersect-with-a-notch-whose-tip-meets-the-top-refuses-in-one-order`,
which has the same words and another cause. P1: plain blocks, and the words blame
the kernel.

## Why

Read from the kernel's record and its code, and not tested by a change.

The crossing is (3, 5, 1), where the notch's tip line meets the edge between the
pocket's floor and its wall. The Boolean classified both edges there, at a vertex of
each operand. Then:

1. The output stage joined each of the two edges across its vertex, so both
   vertices went (`BooleanNaming::edge_joins`).
2. The parting read the tip's edge lying in the floor, and divided it and the floor's
   edge again at the point where they cross (`divide`,
   `crates/topo/src/boolean/slit.rs`). That mints two new vertices, which it then
   fused.
3. `name_parted` (`crates/topo/src/boolean/ops.rs`) records the fusion. Nothing says
   that the new vertices stand where the joined ones stood.

So the result's vertex leads back to no operand vertex, and the naming finds no class
for either edge.

## Next

Each vertex that a parting mints by dividing an edge says which vertex it stands for,
and the naming reads that as it reads a copy (`Fused::stands_for`,
`crates/editor-core/src/names/emit_topo.rs`). A crossing at which no vertex stood
before the parting has no class at all, and needs a refusal of its own or a reading.

## Done when

The scene names in both orders, each name in one place.

## Closed

As "Next" has it: a parting that divides an edge where vertices had stood records which (`BooleanNaming::restood`), and
the naming reads them as it reads a copy (`Fused::stands_for`). Two crossings of one pair of edges are told apart by
their order along the edge, and where that order does not read, neither is said to be of either. The rows are
`a_groove_that_reaches_a_pockets_floor_names` and `stood_at_rows` (`crates/topo/src/boolean/slit.rs`).
