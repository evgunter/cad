---
id: a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face
kind: issue
title: A cut by a fused tool spells a merged face, and a seam beside one, by the tool face least in key order, and names no vertex the union minted where outlines cross
status: open
opened: 2026-11-12
priority: P3
cost: M
refs: [a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections]
---



Filed by SEAL's lane on `a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections`.

## What

A cut by a tool read as its material is restated in the tool's cells (`crates/topo/src/boolean/material.rs`, `Through`). A face of the material that holds several of the tool's faces is the merge of flush faces of two pieces: the stacked plate's and base's sides in `a_tool_of_three_stacked_solids_is_one_material`. The holdings of a region under it name each tool face that the region meets, so the editor names one that meets several `Merged`.

A row of the cut that names that face as an operand-B cell is restated on one of those faces (`Through::input_cell`): the face's own key where it kept one of the tool's, else the first face it holds. A point decided on that face's carrier lies on each tool face's carrier, since they are flush. But a row that decides the face pair itself would name one face of the several.

Not measured: whether any cut's row names such a face. `respell_through_cuts` refuses `RechartedRowUnstated` for the same shape at a sphere re-chart, where only a point's row is stated by the faces that hold it.

## Done when

A row on a merged face of a cut's material is stated by the faces that hold it, or refuses as `respell_through_cuts` does, pinned by a row whose cut decides a vertex on the merged face.

- 2026-11-12 (PR 6860's fix pass): "the first face it holds" is the first by key, which is arena order: a replay-stable choice, but not one the geometry makes. Two readings take it.
  - The minted face's division row (`Through::pieces`) roots the face at that tool face.
  - A seam the union minted with no split parent (`Through::seam_faces`) is restated, in a row, as the meeting of the first tool face on each side.

  The editor names a face holding several tool faces from its holdings (`Merged`), not from that root. Not measured: whether any name reads the root of such a face's division row; the editor's fragment grouping (`descend_face`) is the reader to check.
  - 2026-12-26: answered, no name reads it. `descend_face` (`crates/editor-core/src/names/emit_topo.rs`) reads what the face holds and no fragment row, and is asked only of a face that holds one operand face. That the holdings of such a face name every tool face it was made of, met or not, is `a-cut-by-tools-that-touch-names-every-tool-face-of-a-merged-one` (boxfinish).

## Evidence (2026-11-23, ORBIT `orbit/one-sphere-escape-cut`, PR 7602)

The analogue this row cites, `respell_through_cuts` refusing `RechartedRowUnstated` at a sphere re-chart, is gone: that PR retires the re-chart and the refusal with it. `respell_through_cuts` now reads each cell through the cuts' division rows, one cell for one. The row's own shape, a merged face of the material, is unchanged.

## Merged from a-fused-tools-minted-cells-are-spelled-by-arena-order-and-unnamed (2026-12-24, cost E → M for the whole)

From the delta review of PR 6860, read from code and not measured:
- **The seam's pick.** `seam_faces` takes `first_held` on each side, the least `FaceKey` among the tool faces the material face holds. The faces lie on one plane, so the line lies on the chosen face's carrier, but the chosen face may not reach the seam, and the pick follows arena order, which NS1 forbids a name to read. It needs three or more solids in one fused group, and no fixture builds one.
- **Crossing vertices.** In `big − cross` (the crossing-outline fixture), the two vertices the union minted where the tool's outlines cross are grafted under the material's keys with no naming row. `crossings` re-spells coincidence rows only. Whether the editor names such vertices from their edges is untested.
  - 2026-12-25: tested, and it refuses. The row is `a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named` (borders), which takes this point over.

Done when a three-solid fused group with a seam beside a merged face is built and the seam is spelled by a face that reaches it, chosen by no arena order.

## The fields that still name one (2026-12-27, the review of PR 11914)

The holdings read each region against the tool's own faces (`Through::read_regions`). Four fields that `Through::restate` rewrites still name a merged face by one tool face, `Through::face`'s pick or its like: `BooleanNaming::substituted`, `uncut` and `discards`, by the face of each row, and `BooleanBody::verdicts`, by the B face of each verdict. A discard row's holding is read, and its `face` is not. No name is known to read which face it is.
