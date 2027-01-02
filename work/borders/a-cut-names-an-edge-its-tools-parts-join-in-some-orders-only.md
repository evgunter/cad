---
id: a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only
kind: issue
title: A cut whose tool holds an L flush on two bars is named in three orders of the parts and refuses in the other three
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P0
cost: M
---

## What a user meets

Two bars side by side make an L, and an L of the same section stands on them.
The three are put together as an `Assemble` and cut from a block. Three of
the six orders of the parts build, with the right volume and one set of
names. The other three refuse, "... where parts of the cutting tool meet.
Recourse: unite the tool's parts first, and cut with the union". So a
document that builds stops building when its members are reordered.

| Bar | Bar | L | Cut from |
|---|---|---|---|
| 0..1 × 0..0.2 × 0..1 | 0..0.5 × 0.2..1 × 0..1 | both sections, z 1..2 | 0.3..0.8 × 0.1..0.6 × 1.3..1.6, or × 0.4..0.6 |

On `main` at `a72ea3769d` the three orders panic: "internal error: entered
unreachable code" in `one_operand_chord` or `senses_at`
(`crates/editor-core/src/names/emit_topo.rs`).

Bars that end flush with the plate under them do the same. Each scene builds
in the other orders with one set of names and the right volume, and with one
bar both orders build:

| Plate | Bars, x ±1 × 0.2..0.4 | Cut from | Refuses |
|---|---|---|---|
| ±1 × ±0.5 × 0..0.2 | y -0.3..-0.2 and 0.2..0.3 | -1.2..1.3 × ±0.4 × 0.1..0.3 | 2 orders of 6 |
| ±1 × ±0.5 × 0..0.2 | y -0.3..-0.2 and 0.2..0.5 | -1.2..1.3 × -0.4..0.35 × 0.1..0.3 | 1 order of 6 |

The plate joins last in each that refuses. Not traced. Measured on the cure of
`a-cut-by-two-parts-of-one-width-refuses-as-a-kernel-bug`.

P0: whether a plain cut builds follows the order of its tool's parts.

## Why

Read from the code, not traced. The upright line at (0.5, 0.2) is an edge of
the upper L, and below it a seam between the two bars. Uniting the parts joins
the two stretches into one edge, which keeps one of their keys
(`crates/topo/README.md`, maximal edges). Where it keeps the L's key, the
naming reads the whole of it as the L's edge and builds. Where it keeps the
seam's, `Through` (`crates/topo/src/boolean/material.rs`) can say neither that
it is a piece of the L's edge nor that it is a seam, since faces on its two
sides share an edge of the tool. The kernel tells the naming so
(`topo::OperandEdge::Unread`), and the naming refuses.

The three orders that build name it for the L alone, which is the fault of
`an-edge-a-cut-joins-from-two-of-its-tools-parts-is-named-for-one-of-them`:
one cure may serve both. It shows in the same tool: a block that holds more of
the L (-0.2..1.2 × -0.2..1.2 × 0.4..1.6, say) builds in the same three orders,
and those give more than one set of names.

## Done when

The edge is told as what it was joined of, the six orders give one set of
names, and `an_edge_the_fusing_joined_builds_or_refuses_by_name_in_every_order`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`) admits no
refusal. If that changes a name that the three building orders give today, say
which.

## Closed

Each edge of the cut is read by where it lies along the parts' edges, and never by the
key that the united tool's edge kept (`crates/editor-core/src/names/tool_edges.rs`). The
six orders give one set of names. In the scene of this row the three that built keep
theirs. Lower down, where the block holds any of the stretch between the two bars, the
edge was named for the L, which does not reach there. It is now the seam of its two walls.
`an_edge_the_fusing_joined_is_named_by_the_stretch_the_cut_holds` and
`bars_flush_with_their_plates_edge_are_named_in_every_order` hold it.

## The body itself can follow the order (from BOXFINISH, 2026-12-27)

A slab over x in [-1, 5], y in [-0.5, 1], 6 m long along z, less four tools of one
subtract, all with a corner at (2, 1): (1.6, 0.6), (2.4, 0.6) over z in [3, 7];
(2.5, 1), (2.5, 1.5), (2, 1.5) over [3, 5]; (1.5, 1), (1.5, 0.5) over [3, 5]; and
(1.5, 1.5), (1.5, 1) over [5, 6]. In this order the result has 67 names and with the
four listed the other way round 69, on main `ee16296662a`. **Both are the right solid**: the
volume is 53.27 in both, as the slab less the material that the four hold inside it, and tier 3′
finds nothing on either. They differ by one vertex: the crest on the line x = 2, y = 1 is one edge
from z = 3 to 6 in the first, and is parted at z = 5 in the other, where two of the tools end and
the third starts. So the output's join leaves two pieces of one edge in one of the orders
(`crates/topo/README.md`, maximal edges). Not traced. One of 327 drawn cuts and unions of such
pieces.

## Two tools are enough to leave the vertex (from BOXFINISH, 2026-12-28)

The same slab, over z in [-1, 5], less a lump of two wedges united in this order:
(2, 1), (1.5, 0.5), (2, 0.375) over z in [0.25, 1], and (2, 1), (1.375, 1), (2, 0.5) over
[0.5, 1.5]. The cut builds, and its result keeps a vertex where exactly two edges of one line meet
between the same two faces. It stands where a recorded touch of two edges ends. Found by the review
of PR 11971, in one build at which that PR's two changes are off, so `main` does it too. Every such
vertex among those that the review traced stands at the end of a recorded touch. Not traced further.
