---
id: an-edge-a-cut-joins-from-two-of-its-tools-parts-is-named-for-one-of-them
kind: issue
title: A cut by two parts whose sides run flush names the edge that both lie on for one part, picked by the order of the parts
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---

## What a user meets

Two equal blocks stand one on the other (0.6 × 0.6, bottoms at 0 and 0.2),
put together as an `Assemble` and cut from a block that holds the seam. The
four upright edges of the hole each run along an edge of both parts. Each is
named for one of the two, and which one follows the order of the members. So
is each crossing at its ends: 12 names in all. After a reorder of the members
a saved name of one of them is found no more. A 0.3 block standing in the
corner of a 0.6 one gives the same on the one upright edge that both have
(3 names).

Measured at `f64` on main's naming and on the fix of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`,
which changes none of these names.

That fix does make two scenes build that panicked or refused before, and so lets a
document save names that follow the order. Two bars make an L, 0..1 × 0..0.2 ×
0..1 and 0..0.5 × 0.2..1 × 0..1, cut from the block -0.2..1.2 × -0.2..1.2 with
z 0.4..1.6 or -0.4..0.6. The two orders give two sets of names.

P1: names must not follow the order of the members, and one of equal blocks
stacked is a plain tool.

## Why

The cut unites its tool's parts, and that union joins the two flush edges
into one that keeps one of the keys (`BooleanNaming::edge_joins` of the
fold's step). `Through` (`crates/topo/src/boolean/material.rs`) knows such an
edge (`many_edges`) and does not tell the naming, which finds the kept key in
the tool's table. The rule is N2's (`crates/editor-core/src/names/README.md`,
"Flush edges at a union"): an edge within several that run flush is the
`Merged` of them, and no member is chosen over another.

## Next

`topo::OperandEdge` is where the naming is told what an edge of the fused tool
is. Give it the case of an edge joined of several of the tool's, with all of
them, and name it `Merged`. That changes names that a saved document may
hold, so say which.

## Closed

An edge along several parts' flush edges is `Merged` of them, and a piece of one of them
where the cut holds that part's stretch alone. Each vertex cites the part's edge that it
stands on. `an_edge_along_several_parts_flush_edges_is_of_all_that_it_lies_on` holds it
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`).
