---
id: a-cut-by-two-parts-of-one-width-refuses-as-a-kernel-bug
kind: issue
title: A cut by two parts, one lying right across the other's top, refuses its names as a kernel bug: a piece of a face held as several borders no recorded discard
status: closed
opened: 2026-12-25
priority: P0
cost: M
closed: 2026-12-26
---

## What a user meets

A block stands on another of the same width, flush with it on two opposite
sides and set back on the other two. The two are put together as an
`Assemble` and cut from a block that holds both. The names refuse: "name
emission found a kernel bug ... a piece of a face held as several borders no
recorded discard between them. There is no way through". Both member orders
do. The recipe is fine, and uniting the two first builds.

| Lower, x × y × z | Upper | Cut from |
|---|---|---|
| ±0.3 × ±0.3 × 0..0.2 | ±0.3 × ±0.1 × 0.2..0.5 | ±0.5 × ±0.5 × 0.1..0.4 |
| ±0.3 × ±0.3 × 0..0.2 | ±0.1 × ±0.5 × 0.2..0.5 | ±0.6 × ±0.6 × 0.1..0.4 |

The second is a beam across the lower block, longer than it, and it refuses
with the same words. So does a bar lying across a wider plate, cut from
a block that holds neither end: plate ±1 × ±0.5 × 0..0.2, bar ±2 × ±0.2 ×
0.2..0.4, block -0.9..-0.3 × ±0.4 × 0.1..0.3 (measured on that fix alone). In
each the upper part leaves the lower one's top in two pieces.

Two more, whose blocks hold the bar's whole length. Main refuses both in
every order of the parts with these words, 26 orders in all, and builds both
when the parts are united first (volumes 1.41 and 0.76):

| Supports | Bar | Cut from |
|---|---|---|
| ±1 × ±1 × -0.1..0.1 | ±2 × ±0.2 × 0.1..0.3 | -3..3.5 × ±0.5 × -0.05..0.25 |
| x -1.5..-1, ±0.25 and 1..1.5, each ±0.5 × 0..0.2 | ±2 × ±0.2 × 0.2..0.4 | -3..3.5 × ±0.4 × 0.1..0.3 |

`a_bar_over_its_supports_edges_is_a_piece_of_a_piece`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`) pins the
refusal and turns over with this row. Measured at `f64` on main's naming and on the fix of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`.

P0: a bar laid across a plate and cut out of a block is a plain verb on plain
geometry. It refuses in every order, in words that send its author to report
a bug.

## Where

`emit_topo.rs`, the pass that names the pieces of a face held as several.
The face is divided by the fusing and not by the cut, so the likely cause is
that the cut's discard rows (`BooleanNaming::discards`) hold only the cut's
own: the faces that the inner union dropped between the pieces are in its
steps' rows, which `Through::restate` (`crates/topo/src/boolean/material.rs`)
does not pass on. Read from the code, and not checked.

## Resolution

The cause was as read above. The cut now hands out its tool's fold steps
(`LostRegions::fused`), and naming records them by the union's route
(`Obstacles::record_tool`). The first scene and the block between the bar's
ends are named. Rows:
`a_tools_face_is_divided_by_the_fusing_and_the_cut_together` and the two after
it (`crates/editor-core/tests/emit_union_borders.rs`), each checked against the
union that holds the same pieces.

The beam and the two scenes that hold the bar's whole length no longer refuse
as a kernel bug. They refuse where the bar's rim crosses the lower part's, with
the way round, which is
`a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named`.
