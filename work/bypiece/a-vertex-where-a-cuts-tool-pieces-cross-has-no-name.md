---
id: a-vertex-where-a-cuts-tool-pieces-cross-has-no-name
kind: issue
title: A document's cut by pieces that cross refuses its names where the pieces' skins cross inside the target, though the kernel builds it
status: open
opened: 2026-12-25
priority: P2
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

Not run: whether a tool whose pieces *rest* on each other reaches the same
refusal, where an outline crosses a seat's rim.

## What a fix needs

- A name for a vertex by the tool's own cells: the edge and the face it
  pierces, or the three faces that meet. The kernel knows them
  (`boolean::material`'s `crossings`), and publishes them only in
  coincidence rows.
- It is the name a union's namer gives the same vertex of `x ∪ y`, so that
  is the place to start.
- `work/seal/a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face.md`
  carries a neighbouring question (which tool face spells a seam).

## Done when

The pinned row builds with every vertex named, and the names do not move
when the bars are listed in the other order.
