---
id: a-vertex-where-a-cuts-tool-pieces-cross-has-no-name
kind: issue
title: "A document's cut by pieces that overlap refuses its names where the result keeps a vertex at which the pieces' skins cross, though the kernel builds it"
status: open
opened: 2026-12-25
priority: P1
cost: H
---

## Finding

`t − (x ⊔ y)`, two crossed bars cut out of a block `t` that holds the place
where their skins cross. The kernel builds it: one solid, 14.75. The
document refuses it, at f64 and at `Interval`:

`Naming(UnsupportedSeamVertex { shape: FusedToolPoint })`

An edge of one bar pierces a side of the other there, so the vertex lies on
cells of the *tool* alone, and nothing says how the seam runs through it. Pinned
in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_cut_leaving_the_crossing_of_the_bars_skins_refuses_its_names`).

**An edge between two pieces is named** since PR 11215
(`a_cut_leaving_a_rim_between_two_bars_names_it`).

**How many such cuts refuse** was measured before that PR, over 17 poses of a
block cut by two or three blocks assembled, at `f64` and `Interval` alike, and
not again since: 4 built with every cell named, 7 refused an edge between two
pieces, 4 refused a vertex where the skins cross, among them each target that
holds the whole tool, and 2 refused in the kernel (`LineWedges`, pieces that
touch along an edge). **Uniting the pieces with a node of their own named every
cell** in all 11 poses that refused a name.

Not run: whether a tool whose pieces *rest* on each other reaches the same
refusals, where an outline crosses a seat's rim.

## Design

**The cut names its tool by the union's own table** wherever the kernel united
pieces, and by the `⊔`'s for the pieces it left alone. The union has a name
for each of these cells, as the poses above show, so no new kind of name is
needed. (Agreed in outline with BYPIECE's orchestrator, 2026-12-25.)

1. **The kernel hands out its fold.** A cut unites its tool by the n-ary fold
   and keeps the steps (`ToolMaterial::steps`, `boolean/nary.rs`), in the type
   (`NaryStep`) that a union publishes. Today it restates the cut's naming in
   the tool's cells (`Through`, `boolean/material.rs`), so a vertex or an edge
   that is on no one cell of the tool reaches the document only in coincidence
   rows. The cut publishes the fold beside its result, with which solids of the
   tool each group united.
   *BORDERS' PR 11316 does this step*: `LostRegions::fused` holds a `ToolFold`
   for each group, with its steps, their namings and holdings, and each edge of
   the united tool in the keys of the cut's naming. The namer reads its lost
   regions from it. What is left of this step is the vertices.
2. **The document runs the union's namer over the fold**, each member named by
   its piece's own table as the `⊔` spells it, and gets a table that is total
   over the united tool.
3. **The cut is named against that table**, so its naming has to be told in the
   united tool's cells and not the pieces'. A piece that was left alone keeps
   the `⊔`'s names.

**Open: a face that several pieces share.** Flush faces of two pieces are one
face of the union, whose name lists both. The cut of the `⊔` names such a wall
by one piece's face today
(`work/seal/a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face.md`).
Taking the union's name is more exact, and it renames that wall in every
document that has one: a fillet or a mate on it would lose its reference unless
the old name still resolves. Which of the two it is comes before the rest.

Also to settle: whether a name says that the tool was a `⊔` or a `∪`. If it
does not, swapping one for the other in a document keeps every reference.

## Done when

The pinned rows build with every cell named, and the names do not move
when the bars are listed in the other order.

## Read 2026-12-26 (nothing run)

`FusedToolPoint` is raised at three places, all in
`crates/editor-core/src/names/emit_topo.rs`, for three different lacks:

1. a row of `naming.edge_classes` whose edge is `topo::OperandEdge::Unread`;
2. an operand-B edge classed on one side of the vertex only, where
   `naming.fused_tool` is set ("ends here, at a point the fusing made");
3. a one-operand seam that `fused_sense` finds no sense for.

The error carries only the vertex and the shape, so the refusal does not say
which. Not known: which one the pinned row meets. In 1 the kernel did not say
the edge; in 2 the edge has a name and only the point has none. Next step:
run the pinned row with the three told apart, since the fix may differ.
