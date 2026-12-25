---
id: a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names
kind: issue
title: A block cut by a bolt that is assembled on its plate panics where the block sits on the plate, and refuses its names where it dips in
status: closed
priority: P0
cost: M
opened: 2026-12-25
closed: 2026-12-25
---

## What a user meets

A plate 2 x 2 x 0.2 and a bolt 0.4 x 0.4 standing on it, put together as an
`Assemble`, cut from a block whose side wall crosses the outline of the
bolt's foot.

- **The block's bottom lies on the plate's top:** the evaluation panics,
  "internal error: entered unreachable code: operand edge ... of B,
  classified at result vertex ..., is not named" (`senses_at`,
  `crates/editor-core/src/names/emit_topo.rs`).
- **The block dips into the plate:** the names refuse, "faces ... of operand
  Assemble's body share no edge where a seam chord's rim, derived from
  adjacency alone, needs exactly one" (`NamingError::SharedRim`).

P0: a pocket in the shape of an assembly is a normal cut on plain blocks,
and a panic takes the evaluation down.

## Measured on main `61e3382bf6`, `f64`, through Python

32 poses for each height of the block: offsets 0.33, 0.2, -0.33, 0.5 across
and 0, 0.33 along, half-width 0.4 or 0.25, the members in both orders. The
plate's top is at 0.1 here. The bolt's height, 0.2, 0.3 or 0.5, changes
nothing.

| Block's bottom | Panics | Refuses | Builds |
|---|---|---|---|
| on the plate's top | 26 | 0 | 6 |
| 0.1 or 0.15 below it | 1 | 25 | 6 |

The review of PR 11096 ran 162 poses of a family that dips in: with
`fused_seam` as main has it, 155 refuse, 5 panic and 2 build.

**The way round:** unite the bolt and the plate first, or list the two as
separate tools of the subtract. Both built in all 96 poses tried of each.

## Why

The cut reads its tool as material, so it fuses the assembly's two pieces
along the outline of the bolt's foot (`BooleanNaming::fused_seams`). The
operand's own body has no such edge, so its table has no name for it. The
edge pass names a chord that comes off a live fused seam as a seam of the two
pieces. The vertex pass then asks the operand's table for the edge that the
chord crosses, and there is none. Where the seam's key died before the graft,
the edge pass does not know it for a fused seam and refuses first. Reading
the dead key there only moves that refusal to the panic (109 of the 162
poses).

## A cure, not tried

The edge pass names such a chord `Seam` of the tool's two faces. So the
vertex pass would cite a fused seam by the same name in place of the
operand's table, with its sense read off the two sides, as
`EdgeReading::Sides` does for a seam. Then `fused_seam` can read dead keys
too, and the refusal goes with the panic. The care is in who says which side
the crossing enters by: the seam lives in the tool's fused body, which the
naming is not handed.

## Done when

All 96 poses build, with one set of names in both member orders and the
volume of the united tool's cut, and `senses_at` names or refuses a crossing
of a fused seam and never panics.

## Closed (2026-12-25)

The kernel now says what each edge that the fusing made is: a piece of an
edge of the tool, or a seam between two of its solids, with the tool's faces
on either side (`BooleanNaming::operand_edge`). The naming asks that one read
where it guessed three times, and a fused seam at a vertex is one of the
vertex's lines. All 96 poses build, with one set of names in both member
orders and the united tool's volume.

Two things of the fused tool still refuse, by name: a point that the fusing
itself made (`a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named`),
and an edge that it joined of a part's edge and a seam, which refuses in some
orders of the parts
(`a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only`). Neither
panics.
