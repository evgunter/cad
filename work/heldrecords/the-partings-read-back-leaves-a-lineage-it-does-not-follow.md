---
id: the-partings-read-back-leaves-a-lineage-it-does-not-follow
kind: issue
title: The parting's read-back to input cells follows the clone views, the join's chords and divisions and the parting's own mints; a cell any other stage minted refuses LineageUnread
status: closed
opened: 2026-12-07
priority: P1
cost: M
refs: [editor-core-cannot-name-a-partings-result-cell-row, the-input-spelled-partings-arms-no-suite-reaches]
closed: 2026-12-07
---

Filed by `heldrecords/spell-parting` (PR 8687), at its dual review
(seats A MINOR-2 and B MINOR-1).

## What

The parting keys its own row (`ArcOnFace`, `LineOnCurvedFace`) in the
input edge and face it read, through a read-back that inverts only some
of the op's mints:

- `crates/topo/src/boolean/ops.rs` `output_input_end`: each operand's
  key view (`KeyView::edge_from`/`face_from`), the join's chords along an
  input edge (`Descendants::along`, read backwards), the join's face
  divisions (`Descendants::fragments`, `Minted::root`) and the
  reduction's mints (`input_end`);
- `crates/topo/src/boolean/slit.rs` `part_riders`: the parting's own
  mints, `edge_from`/`face_from` (`Minted` lists): each division's
  pieces of the edge and of each loop edge it crossed (`Division::minted`),
  each parting's twin, each divided face.

A cell any other stage minted on an input cell (a re-description, a
join or a merge of `finish_output` that leaves a fresh key, the zip's
own keys outside the ledger's `Incidence`) reads back to none. It is
not read as minted (`Unspelled::Minted` is only an edge the ledger's
clone holds): the parting refuses `EdgeInFaceGap::LineageUnread`, a
typed defect, and `join_input_edge` drops the join's row as it drops a
minted edge's (`join_rows`).

No suite reaches `LineageUnread` (PR 8687's hosted per-test lists match
main at the default ε and 1e-12, nothing built→refused).

## Owed

Each stage that mints a key on an input cell after the clone hands that
lineage to the read-back, or the read-back reads it (the output stage's
`Descendants::cells` substitutions are the forward map's), so that
`LineageUnread` is unreachable by construction; or a witness of a stage
the read-back misses, pinned beside the fix.

## Citations

- `crates/topo/src/boolean/ops.rs` `output_input_end`, `Unspelled`,
  `join_input_edge`.
- `crates/topo/src/boolean/slit.rs` `part_riders` (the `Backed::Own`
  arm's spelling), `Division::minted`, `EdgeInFaceGap::LineageUnread`.

## 2026-12-07 — inventory, the missed stage, and why `LineageUnread` stays

Every stage between the clone and the parting's read-back, and whether
`output_input_end` / `part_riders` follows what it mints on an input
cell:

| Stage | Mints | Followed |
|---|---|---|
| Clone, B's graft | key views | yes: `KeyView::edge_from`/`face_from` |
| Reduction's splits | edge pieces | yes: `input_end` (`Mints::root`) |
| Join (insertion) | chords along an edge; chords across a face, section edges; face divisions; null faces | along: `Descendants::along`; across/section: `Unspelled::Minted` (the ledger's incidence holds every clone edge); divisions: `Descendants::fragments`; null faces die in the zip |
| `setopfinish` | section faces (`mfkrh`) | die in the zip; carve and revert mint nothing |
| zip, `split_cones` | `mef`+`kef` transients, null edges, section faces | none survive; a seam edge is a section edge (`Minted`) |
| `share_points`, `movefac`, `share_recorded_points` | points, shells | no cell keys |
| `finish_output` (closing, merge, re-description, slivers, join) | none: each kill keeps a survivor's key (`kev`, `kef`, `ring_move`) | the substitutions name only keys that existed before them, so a live cell is never one of their mints |
| `part_riders`: `divide`, `part` | pieces, twin, divided face | yes: `Division::minted`, the twin and divided-face rows |
| `part_riders`: `rest_on_boundary` | the piece of a boundary edge an end rests on | **no** (fixed) |
| `merge_after_parting`'s join rows (`Remerge::fold`) | none of its own; reads the parting's mints | **no**: read through `output_input_end` without the parting's lineage, dropping a join onto a twin or piece (fixed) |

Witness of the missed split: a probe panicking wherever any live edge
or face reads back `Lineage` at each parting iteration hits it in
`sweep` `a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face`
and `pi_seam_and_kiss_through_the_boolean::a_dome_sunk_across_the_tubes_seam_rulings_builds_every_op_undeclared`
(an edge whose provenance is `SplitEdge`, root itself, after the first
parting). Neither reads the piece as a rider, so neither refused.

`LineageUnread` stays a typed defect: the `finish_output` row is a
reading (each stage keeps a survivor's key), not a type, and a stage
that one day mints a surviving key on an input cell would reach it.

## 2026-12-08 — after review: one read-back value, and a check on every Boolean

The parting writes its mints into the op's one read-back
(`ops.rs` `ReadBack`), which roots every cell through them before
reading it. The joins after the parting (`Remerge::fold`) take that
value, so no reading after a parting can leave its lineage out.
`ReadBack::debug_every_cell_reads_back` asserts, where debug
assertions are on, that every live edge and face reads back at the
parting's entry and exits: the inventory's "keeps a survivor's key"
rows are checked on every Boolean in every suite. The remerge's
composition is pinned below the door
(`ops::join_row_rows::the_joins_after_the_parting_read_its_twin_as_the_edge_it_parted`).
A door witness would be a twin along a curved floor's ruling left at a
degree-2 vertex, which is the V-keel along a revolved cylinder's ruling.
That pose refuses upstream today
(`a-keel-along-a-revolved-cylinders-ruling-refuses-at-the-revolves-seam`,
`a-keel-on-a-revolves-seam-ruling-refuses-a-classification-invariant`).
