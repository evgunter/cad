---
id: a-cut-that-trims-a-kept-face-leaves-a-record-on-it-stale
kind: issue
title: A cut whose apex is zipped onto a face's boundary at a vertex recorded as resting on that face carries the record on, and the gate refuses the result stale
status: closed
closed: 2026-12-06
opened: 2026-11-22
priority: P0
cost: M
branch: heldrecords/zip-stale
pr: 8487
---


Found by PR 7124's review fix pass (`embed/records`, 2026-11-23), in
the slow set: the at-rest gate now reads every record a door hands it,
and here it reads one the Boolean's carry should have retired.

**The shape.** `crates/topo/tests/a_vertex_read_by_two_sector_passes.rs`,
scenes "under the lying pyramid's ray" and "continuing the lying
pyramid's face", op `y − x`, all five poses of each (and the variant
with the pyramid lying 0.5ε off the top). `y` is the plate united with
a pyramid lying on its top, holding `VertexOnFace` of the pyramid's
touching vertex on the plate's top, confirmed at `y`'s own gate. `x`
is a pyramid hanging below the top whose apex is at that vertex's
point.

**What happens.** No division touches the top: the join logs no
fragment of it. The finish's zip puts the cutter's apex on the top's
boundary, so on the result a second vertex sits on the recorded
vertex's point and the top's boundary runs through it. Both recorded
cells survive under their keys, the cut's lineage states both as
kept, the carry lands the record as on kept cells (`topo::Lineage`:
"relying on each image being on its input cell's carrier and holding
its old interior"), and the result's gate reads it:
`StaleContactDeclaration { VertexOnFace }`,
`BooleanError::ResultInvalid`. On main the cut builds and ships the
record. The record is false on the result (the touch is on the face's
boundary now, where the true record is the vertex pair), so the
refusal is true; the op is valid, so the defect is the carry's.

**Owed.** A face whose boundary the zip ran through a recorded touch
does not hold its old interior there. The Boolean's lineage states
the seam cells the zip put on it, so the carry reads the record
against them: it re-lands as the vertex pair, or is retired, and the
cut builds. What stopped a first attempt is below. With
`a-stale-carried-record-meets-three-different-ends`, which asks for
one rule for a record a carry finds stale.

**Pinned** as refusals in both tests' tables (`REFUSING`; `STALE` in
`a_vertex_read_again_classes_every_edge.rs`), ten cells. They come
out of the tables with the fix.

**Why P0** (EMBED orchestrator, 2026-11-23; HELDRECORDS may re-band
it). A valid cut that builds on main refuses on PR 7124's head. Main
ships the false record, so the refusal is the better of the two
answers, but it is a body that stops building, and nothing but this
row's fix brings it back.

**The bounded fix was tried and stopped** (PR 7124, 2026-11-23, on
the orchestrator's ruling: read the record with the divided-cell
machinery, stop if it needs more). Traced on "under the lying
pyramid's ray", `y − x`:

- The top is not trimmed by any division the lineage records. The
  cutter's apex meets the top at the recorded vertex's point, and the
  finish's zip puts that apex on the top's boundary: on the result a
  second vertex sits on the recorded vertex's point, and the top's
  boundary passes through it. `Descendants::fragments` has no row for
  the top (its own text: the zip's divisions are in no row of it), so
  `operand_fate` answers `Kept`: the record is false because the
  touch is now on the face's boundary, where the true record is the
  vertex pair. (This row first said the cut carves the top away under
  the vertex; it does not.)
- Stating the top as divided (one piece, remainder removed) wherever a
  row of the reduction's own names it makes the carry read the pair,
  as asked. `RecordConfirm::meets` then answers that the vertex and the
  top **meet**, on the body the carry reads, and the record lands
  again; the gate's `census::confirm_only` reads the same pair stale
  on the body it is handed. So the divided-cell reading and the gate's
  reading disagree on a vertex at a boundary vertex of the face (or
  the body changes between the carry and the gate; not separated).
- The record also re-enters beside the carry: the vertex groups in
  `carry_rows` place each carried vertex-on-face row again through
  `place_found`, by lineage, unread.

Owed, and past the bound: one answer for a vertex on a face's boundary
vertex in both readings; and the zip's seam cells stated in the
lineage of the face they land on, so that a record there is read, and
re-lands as the vertex pair or is retired. The ten cells stay pinned.

The two readings' disagreement has its own row:
`work/censusread/two-readers-of-a-vertex-on-a-faces-boundary-vertex-disagree.md`.

The pins name the finding since PR 7124's second fix pass: the ten
cells refuse on `StaleContactDeclaration { VertexOnFace }` alone, so a
change in either reader's answer reddens them.

## 2026-12-06 — the step that moves the apex is the parting, and its own record rewrite was the defect

Separated first
(`two-readers-of-a-vertex-on-a-faces-boundary-vertex-disagree`, its
2026-12-06 section): the carry and the gate read different bodies and
agree on each. The cutter's apex reaches the top's boundary in
`boolean::slit::part_riders`, after the carry: the cutter's edge along
the ray lies in the top with both its faces leaving the line into the
plate's material, and the parting builds it as a zero-area ring of the
top. So the cells on the top that the record has to be read against are
the parting's, not the zip's, and `Descendants::fragments` was never
the place they could be stated.

`part_riders` rewrote the result's records by hand: it dropped the
parted edge's and its ends' records on the face as structure and kept
every other one as it was. It now reads each other record that names a
face it rode in and did not divide again, through the one carry
(`boolean::records::landings`), the face divided into itself and the
parting's cells (the edge, its twin, their ends and copies), every
other cell kept. `(12, top)` meets nothing but 17 there, so it lands on
the vertex pair `(12, 17)`, which the reduction's vertex group had
already recorded; a record that meets nothing refuses
`CarryRefused { row: RefusedRow::Parted, .. }` (stale) at the door
instead of at the gate. The ten cells build at every pose, and the
off-band variant (the pyramid lying past the band) with them.

The `carry_rows` re-entry (`place_found` for carried vertex-on-face
rows) re-lands nothing the carry retired: it walks only the rows
`carried()` landed, each restated in clone keys from the `back` images
the landing used, and chases them through the same `Descendants::live`
those images came from. It is a second chase of a landing, not a
second landing; this row's record never reached it as retired, since
the carry was right to keep it on the carry's body.
