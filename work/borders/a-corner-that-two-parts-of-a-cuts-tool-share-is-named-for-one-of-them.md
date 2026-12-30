---
id: a-corner-that-two-parts-of-a-cuts-tool-share-is-named-for-one-of-them
kind: issue
title: A corner that two parts of a cut's tool share is named for one of them, by the order of the parts
status: closed
opened: 2026-12-29
priority: P1
cost: M
branch: borders/a-point-a-tools-parts-make-is-named
closed: 2026-12-29
---

## What a user meets

A block, `x` in 0..3, `y` in 0..2, `z` in 1..4, is cut by two blocks put together as an
`Assemble`: one of 1..4, 0..3, 0..3, and one of 1..3, 0..4, 2..3. The two overlap, and
both have a corner at (1, 0, 3). The cut's vertex there is named for the one block's
corner in one order of the parts, and for the other's in the other. The edges that end
there state it among their ends, so their names follow the order too. A selection by such
a name goes to nothing when the parts are listed the other way round.

In 3,000 random cuts by two or three prisms, 59 have such a vertex, 72 in all, and no
name of these cuts follows the order for another reason.

P1: a wrong name. `crates/editor-core/src/names/README.md`, "Vertices": where several
members have a vertex at a point, it is the `Merged` of them.

## Why

The union of the tool's parts makes one vertex of the two and keeps the key of either. The
cut names it by that key. An edge that the union joined had the same fault, and is read by
where it lies now (`crates/editor-core/src/names/tool_edges.rs`).

What tells which vertices of the tool one of the united tool stands for is also what
`work/borders/a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named.md` needs, so the
two are one piece of work.

## Two parts that touch and do not overlap (2026-12-29)

Two rounded plates side by side on a square one, all one `Assemble`, cut from a block
that holds the seat: `three_parts_at_rest_cut_as_one_as_they_do_in_turn`
(`crates/editor-core/tests/parts_whose_rims_meet_rest_quietly.rs`). Where the two touch,
four corners of the pocket are named for one of the two, and `Merged` of both where the
three cut in turn. An arc that ends at such a corner on the pocket's ceiling states its two
ends in a `Fragment`, though it is whole, and in turn it does not. Two parts with flat
bevels in place of the rounds give the same corners.

## Done when

The vertex is `Merged` of the two corners in every order, and a test holds a cut by two
and by three such parts to it.

## Closed (2026-12-29)

A vertex of the united tool is read by where it stands: every corner of the tool at its
point, on a face that one of its faces holds (`ToolEdges::at_vertex`). Several are the
`Merged` of them. Held by `a_corner_that_parts_of_a_cuts_tool_share_is_of_all_of_them`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`), with two parts and with
three, in every order.
