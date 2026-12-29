---
id: one-members-part-of-a-lost-region-in-two-pieces-is-read-as-one-divider
kind: issue
title: Where a region was lost from merged tops, one member's part of it that is in two pieces is read as one divider
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
refs: [two-parts-of-one-lost-region-that-stand-apart-are-one-divider]
branch: borders/part-in-pieces
---


Left by the unit that made each member's part of a lost region an obstacle of its own.

## The shape

Blocks, `[x] × [y] × [z]`, and one prism:

- `b`, a U 2 high on the polygon `(0,0) (4,0) (4,3) (6,3) (6,0) (9,0) (9,5) (0,5)`;
- `c = [4,6] × [0,3] × [0,2]`, which fills the U: one top at `z = 2`;
- `a = [2,7] × [-1,3] × [1,3]` covers all of `c`'s top and a part of each of `b`'s arms;
- `e = [7,8] × [-1,6] × [1,4]` divides what is left.

`c` holds nothing of the finished top. `b` lost `[2,4] × [0,3]` of one arm, and of the
other `[6,8] × [0,3]` with `[7,8] × [3,5]`. The two stand 2 apart, and the first borders
the large piece alone.

- Right for the large piece: `a:y=3` and `e:x=7`.
- Read: `a:x=2` as well, silently, in 8 of the 24 member orders: those in which `b` and
  `c` have merged before `a` covers them. Before that unit it was the same 8.

## No U is needed

A plate with a pocket that another block fills, and one rib across both, is enough: the
rib's own part of the plate is in two pieces.

- `m0`, a plate `[0,10] × [0,9]` with a hole `[2,8] × [2,7]`, `m1 = [5,6] × [5,7]` and
  `m2 = [7,8] × [1,7]`, all of `z` in `[0,2]`;
- `m3 = [3,5] × [4,9] × [1,3]`, and `m4 = [7,8] × [1,10] × [1,4]`.

The order `m0 m2 m1 m3 m4` cites `x = 7` and `y = 1` too many (the review of #11313).

## Why

`Obstacles::nodes_of` (`crates/editor-core/src/names/borders.rs`) makes one obstacle of
each member's part, whatever pieces it is in. The part is held by its outline
(`topo::HeldPart`), whose stretches fall into closed loops. Two loops that do not touch
are two pieces, or a piece and its hole, and the part does not say which.

What is to be decided is that, for loops of lines and arcs in one plane. `HeldPart::touches`
cannot: a point of either loop lies in the part's closure in both cases.

## Read 2026-12-26 (nothing run)

`Obstacles::nodes_of` is no longer in the code. Its work is now in
`Obstacles::losses_of` (`crates/editor-core/src/names/borders.rs`), which returns
one `Loss` for each member's `HeldPart`, and the fault is still there: nothing
splits a part. `Obstacles::touch` carries a *Not yet* that links this row.

What a split has to work from (`crates/topo/src/boolean/overlap.rs`): `HeldPart`
holds `stretches` as a plain list with no loop order, and `within`, the region
and the face that hold it. So the loops must first be chained by their ends. The
inside test that `HeldPart::touches` uses (`holds`) asks for a point within all
of `within`, so it cannot part two pieces, as the row says. What is missing is a
containment test of one chained loop against another. The place for the answer is
`losses_of`, as several `Loss` values for one key; `plane_walls` already keys
its answers by loss and not by region.
