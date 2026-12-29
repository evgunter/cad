---
id: a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only
kind: issue
title: A cut whose tool holds an L flush on two bars is named in three orders of the parts and refuses in the other three
status: dispatched
opened: 2026-12-25
priority: P0
cost: M
branch: borders/a-fused-tools-steps-are-named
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

## Read 2026-12-26 (nothing run)

What the "Why" says of `Unread` holds in the code: `Through::of`
(`crates/topo/src/boolean/material.rs`) puts such an edge in `run_together`, and
`restate` turns a made edge with no `piece_of` into `FusedEdge::Unread`.

Why the order matters: for two straight edges with no crease, `kept_edge`
(`edge_join.rs`) always answers the second. `joinable` takes the two from
`Pass::starts`, filled in half-edge arena order. So the key kept follows the
arena, not which stretch is a tool edge.

The record a cure needs exists: each step's `BooleanNaming::edge_joins` has both
`kept` and `gone`, and `join_covers` lists every edge a kept one holds. Of the
joins themselves, `Through::of` reads `kept` alone, into `many_edges`. Next step:
whether both stretches' tool edges and seams can be read off `join_covers` there.

## The body itself can follow the order (from BOXFINISH, 2026-12-27)

A slab over x in [-1, 5], y in [-0.5, 1], 6 m long along z, less four tools of one
subtract, all with a corner at (2, 1): (1.6, 0.6), (2.4, 0.6) over z in [3, 7];
(2.5, 1), (2.5, 1.5), (2, 1.5) over [3, 5]; (1.5, 1), (1.5, 0.5) over [3, 5]; and
(1.5, 1.5), (1.5, 1) over [5, 6]. In this order the result has 67 names and with the
four listed the other way round 69, on main `ee16296662a`. Not traced, and which of
the two holds an edge too many or too few was not looked at. One of 327 drawn cuts
and unions of such pieces.
