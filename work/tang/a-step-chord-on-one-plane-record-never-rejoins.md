---
id: a-step-chord-on-one-plane-record-never-rejoins
kind: issue
title: A STEP chord between two faces on coincident plane records imports as two one-record Chart pieces that the join never rejoins
status: open
opened: 2026-11-30
priority: P2
cost: M
---



## Finding

Filed by TANG's edge-join lane (`tang/edge-join-pair-loci`, PR 7875),
from its attempt to reach the carrier arm through the real import door.

The test case: a unit brick whose top face is two faces on two plane
records split by its diagonal chord. It is exported with
`step_export::step_string`, and the file is edited to cut the chord's
`EDGE_CURVE` in two at a new `VERTEX_POINT` on the same `LINE`. The
probe is kept at the lane's scratch as `two_plane_records_chord.rs`; it
is not committed.

`step_import::import_step` imports it as 7 faces and 14 edges. The
coincident-records rung folds the two plane records into one
(`NormalizationKind::OneRecord`), so the two chord pieces are
one-surface `Chart` edges on that record, not `OnPair`.
`topo::boolean::edge_join::joinable`'s planar path requires distinct
keys, and its iso arm finds no iso family of the plane's chart for the
diagonal, so the cut vertex stays, against D1's maximal edges. Two faces
on one surface record sharing an edge also break maximal faces. That
suggests the import should merge them, which would remove the chord
altogether.

Which door owns the fix is open:
- the import's merge of faces on one record (`step-import`'s
  `assemble`);
- or the join's one-surface arm reading a `Chart` edge off every iso
  family on its carrier, as the carrier arm reads an `OnPair` edge
  (`edge_join::one_carrier`).
