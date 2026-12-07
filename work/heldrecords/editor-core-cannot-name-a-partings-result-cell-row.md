---
id: editor-core-cannot-name-a-partings-result-cell-row
kind: issue
title: editor-core's name_rows panics on a Boolean parting's own row, keyed in result cells (ArcOnFace, LineOnCurvedFace): NamedCell has no result variant
status: closed
closed: 2026-12-07
opened: 2026-12-07
priority: P1
cost: M
design: true
refs: [the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record, plane-lines-cite-the-partings-own-row]
---

Found by `heldrecords/slit-pinch-records` (PR 8628), on the review's
finding A.

## What

The Boolean's parting (`crates/topo/src/boolean/slit.rs` `part_riders`,
`edge_on_face`) mints its own decision row of the edge it parts. That
is `DecisionSite::ArcOnFace` for an arc (PR 7481), and `LineOnCurvedFace`
for a line on a curved floor (PR 8628). The row is keyed in
`RowCell::Result` cells: the parted edge exists only in the result.

editor-core names every row a node's value carries
(`crates/editor-core/src/coincide.rs` `name_rows`, through
`eval/wire.rs` `recording` and the union fold). `NamedCell` has
`Entity` (an input's name), `Tool` and `Piece`, and no result variant.
So a result cell panics:

> internal error: entered unreachable code: a node's coincidence row
> names result cell Edge(EdgeKey(21v3)), though the at-rest census is
> the only producer of a result cell (no import mints one) and its rows
> reach the at-rest checks, never `name_rows`

## Reach

- On PR 8628's WIP `d3ccd8ad61`, where plane lines also cited the
  parting's own row,
  `crates/editor-core/tests/a_keel_on_the_floor_names_its_two_edges.rs`
  `a_keel_on_the_floor_names_its_two_edges_apart` panicked there. That
  WIP was not kept (PR 8628 took option B below).
- On main today it is latent: any editor-core document whose Boolean
  parts an arc, or a line on a curved floor that then builds, reaches
  it. No suite does.
- I could **not** write a minimal main repro quickly. The natural one is
  a washer revolved about y, less a V-ring revolved about the same axis
  with its keel circle on the washer's floor. The editor-core test
  fixtures could not place a revolved operand in another body's space
  (`against` and `Subtract` read the Revolve's port ambiguously, then
  the spaces differ). A repro would draw the V on the washer's face, as
  `a_subtract_of_tools_meeting_on_a_rim.rs` draws its elbow.

## Options

- **(A)** editor-core names a result cell from the node's own output
  table: a new `NamedCell` variant (an output name), with `recording` and
  the fold handing `name_rows` the output tables. One evidence shape
  everywhere. It is a naming design change: `NamedCell` is matched in
  about 91 places outside `coincide.rs` (the viewer, the pncad document,
  replay, checks).
- **(C)** The kernel keys the parting's row in input cells: the operand
  edge and the operand face the parted edge and its floor descend from,
  through the reduce lineage. editor-core stays as it is. But the parted
  edge exists only after the parting, so the row names its ancestors,
  which a division may have split.

Until one of them lands, a parting's own row reaching editor-core
panics rather than refusing typed. The interim could be a typed
`NamingError` in place of the `unreachable!`.

## Citations (at `ef2df52531`)

- `crates/editor-core/src/coincide.rs:1702` `name_rows`; its
  `unreachable!` on `RowCell::Result`, `:1717`; `NamedCell`, `:216`.
- `crates/editor-core/src/eval/wire.rs:172` `recording`, which calls it.
- `crates/topo/src/boolean/slit.rs:3019` `edge_on_face`, which mints the
  row; `crates/topo/src/coincidence.rs:248` `ArcOnFace`, `:255`
  `LineOnCurvedFace`.
- The test reached under the WIP:
  `crates/editor-core/tests/a_keel_on_the_floor_names_its_two_edges.rs:18`.

## 2026-12-07 — option (C), by type

`heldrecords/spell-parting` keys the parting's row in input cells and
makes a result cell unrepresentable in an operation's row:

- `topo::Coincidence<C = RowCell>`; `RowCell` is `Input | Tool`, and a
  body's row about its own cells is `topo::OwnRow = Coincidence<Cell>`
  (the at-rest census, `Body::one_record_across`). editor-core's
  `name_rows` takes `&[topo::Coincidence]`, so its result-cell arm is
  gone by type.
- `crates/topo/src/boolean/slit.rs` `part_riders` reads the edge and the
  face `holding` read back to the op's input cells
  (`crates/topo/src/boolean/ops.rs` `output_input_end`: the key views,
  the join's face divisions, the reduction's mints; and the parting's own
  divisions and twins) and spells the pair through `ops::spell`. An edge
  the op minted refuses `EdgeInFaceGap::MintedEdge`.

The natural document repros still refuse before a parting's row reaches
`name_rows` (`a-v-ring-keel-on-a-blocks-face-refuses-naming-its-corner-copies`,
`a-keel-along-a-revolved-cylinders-ruling-refuses-at-the-revolves-seam`).
