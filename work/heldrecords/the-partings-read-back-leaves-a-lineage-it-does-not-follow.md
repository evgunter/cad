---
id: the-partings-read-back-leaves-a-lineage-it-does-not-follow
kind: issue
title: The parting's read-back to input cells follows the clone views, the join's chords and divisions and the parting's own mints; a cell any other stage minted refuses LineageUnread
status: open
opened: 2026-12-07
priority: P1
cost: M
refs: [editor-core-cannot-name-a-partings-result-cell-row, the-input-spelled-partings-arms-no-suite-reaches]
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
