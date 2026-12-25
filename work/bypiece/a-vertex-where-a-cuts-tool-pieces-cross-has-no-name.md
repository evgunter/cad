---
id: a-vertex-where-a-cuts-tool-pieces-cross-has-no-name
kind: issue
title: A document's cut by pieces that overlap refuses its names where the result keeps a vertex or an edge between two of the pieces, though the kernel builds it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## Finding

`t − (x ⊔ y)`, two crossed bars cut out of a block `t` that holds the place
where their skins cross. The kernel builds it: one solid, 14.75. The
document refuses it, at f64 and at `Interval`:

`Naming(UnsupportedSeamVertex { shape: OneOperandSeam })`

An edge of one bar pierces a side of the other there, so the vertex lies on
cells of the *tool* alone. `name_boolean_vertices`
(`crates/editor-core/src/names/emit_topo.rs`) spells a seam vertex by a side
of each operand and has no spelling for one operand's own crossing. Pinned
in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_cut_leaving_the_crossing_of_the_bars_skins_refuses_its_names`). Main
refused this pose too, in the join.

**An edge between two pieces refuses too**, as
`Naming(SharedRim { found: NotAdjacent })`: `rim_among` looks in the `⊔`'s
own table for the edge that two tool faces share, and faces of two pieces
share none. Pinned beside the first
(`a_cut_leaving_a_rim_between_two_bars_refuses_its_names`).

**Most such cuts refuse.** Over 17 poses of a block cut by two or three
blocks assembled, at `f64` and `Interval` alike:

| Result | Poses |
|---|---|
| builds, every cell named | 4: the target meets one piece alone, the pieces are apart, one is inside the other, or their faces are flush and the strip crosses no wall |
| `SharedRim … NotAdjacent` | 7: a strip through one bar's top and across the other (short, long, one side, in the side, over a stack), over two flush bars, and with a third bar clear |
| `UnsupportedSeamVertex` | 4: the skins cross inside the target, among them each target that holds the whole tool |
| the kernel refuses (`LineWedges`) | 2: pieces that touch along an edge |

**Uniting the pieces with a node of their own names every cell** in all 11
poses that refuse a name.

Not run: whether a tool whose pieces *rest* on each other reaches the same
refusals, where an outline crosses a seat's rim.

## What a fix needs

- The name that a union's namer gives the same vertex or edge of `x ∪ y`: it
  has one for each, as the poses above show. So the cut's tool operand is
  named by the union's table wherever the kernel united pieces, and by the
  `⊔`'s for the rest.
- For that the kernel has to hand out its fold's naming. It keeps the fold's
  steps (`boolean::nary`'s `ToolMaterial`), and tells the result in the
  tool's cells instead (`boolean::material`'s `Through`: `crossings`,
  `seam_faces`), so a vertex or an edge that is on no one cell of the tool
  reaches the document only in coincidence rows.
- `work/seal/a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face.md`
  carries a neighbouring question (which tool face spells a seam).

## Done when

The pinned rows build with every cell named, and the names do not move
when the bars are listed in the other order.
