---
id: a-vertex-where-a-cuts-tool-pieces-cross-has-no-name
kind: issue
title: A document's cut by pieces that overlap refuses its names where the result keeps a vertex at which the pieces' skins cross, though the kernel builds it
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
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

## Closed (2026-12-26): one row for one question

BORDERS' `a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named` (P1) asks
the same, and is next on that program. The scene and the pinned test above are
in it now, as a second shape of the point.
