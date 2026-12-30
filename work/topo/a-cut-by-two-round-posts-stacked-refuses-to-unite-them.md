---
id: a-cut-by-two-round-posts-stacked-refuses-to-unite-them
kind: issue
title: A cut whose tool is two parts stacked on one round rim, two drilled plates or two posts of one radius, refuses while it unites them, and their Union builds
status: closed
opened: 2026-12-26
priority: P0
cost: M
branch: borders/a-point-a-tools-parts-make-is-named
closed: 2026-12-29
---

## What a user meets

Two plates of 2 × 2 × 0.2, each drilled through at its middle with radius 0.3, lie one on
the other, put together as an `Assemble`. A cut by the two refuses in both orders:
"fusing the cut's resting tool pieces into one material refused: an edge of the first
operand touches or crosses a face of the other operand away from that face's edges". The
cut by their `Union` builds. It is so wherever the block stands, clear of the holes too,
and where the upper plate is the smaller. Where its hole is the wider and on the same axis
the cut builds.

Two posts of radius 0.3 and height 0.2 stand one on the other, put together as an
`Assemble`: a bolt's shank carried on by another. A cut by the two refuses in both
orders and wherever the block stands: "fusing the cut's resting tool pieces into one
material refused: an edge of the first operand touches or crosses a curved face of the
other operand away from that face's edges, and the Boolean cannot yet settle where or
whether it passes through" (`CurvedPierceUnsupported`). A plate under the posts changes
nothing. Cutting by the `Union` of the same two posts builds, with the right volume.

Measured at `f64` with six blocks (corners, a half, all round, and one whose top is the
posts' joint).

P0: two plain drilled plates, or two plain cylinders, and there is no word in the refusal
of the way round that works.

## Why

Not traced. The edge should be the one post's rim or side, which lies on the other's
side. The document's `Union` and the cut's own fold (`[topo.cut-material]`,
`crates/topo/README.md`) are both unions of the two, so what differs is what each is
told: the cut's fold takes the touch between the two flat ends from the assembly's
record.

## Both build with the seat's walls told (2026-12-29)

On `atrest/seats-that-share-a-rim` the cut's fold is told of the walls beside a seat what
the parts' own union says of them (`tool_parts`, `crates/topo/src/boolean/nary.rs`), and no
longer of the seat alone. The posts and the drilled plates build then, in both orders, with
the volume of the cut by their `Union`:
`parts_stacked_on_one_round_rim_are_cut_as_their_union`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`). The smaller upper plate
was not run.

## Done when

The cut builds in both orders. Its names are then new ground: no scene has yet shown an
edge that two round parts share to `crates/editor-core/src/names/tool_edges.rs`.

## Closed (2026-12-29)

PR 11556 cured the refusal: the fold is told what the parts' own union says of the walls beside
a seat. The names are the same in every order since the corners that both parts have are the
`Merged` of them
(`work/borders/a-corner-that-two-parts-of-a-cuts-tool-share-is-named-for-one-of-them.md`). Held by
the row above, and by `a_cut_by_round_parts_stacked_is_named_in_every_order` (same file), over eight
stacks, drawn and turned: posts of one radius and of two, a waist, three posts, drilled plates, the
smaller upper plate, a wider hole and a head on a drilled plate.
