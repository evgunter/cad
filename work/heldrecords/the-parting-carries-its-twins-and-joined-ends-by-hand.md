---
id: the-parting-carries-its-twins-and-joined-ends-by-hand
kind: issue
title: The parting carries a record of its own edge, a divided end or a joined end by hand, beside the one carry its re-read uses
status: open
opened: 2026-12-06
priority: P2
cost: M
---



Found in review of PR 8487 (`heldrecords/zip-stale`, 2026-12-06).
`boolean::slit::part_riders` rewrites the result's records in two
ways. A record naming a face a parting rode in goes through the one
carry (`reread_on_parted` → `boolean::records::landings`). Every other
record is rewritten by hand, in the loop over `records.rows()`:

- `settle`: a joined end's record becomes its kept vertex's; a record
  the joint makes one cell or incident is dropped;
- `dropped`: the parted edge's and its kept ends' records on the face
  it lay in are dropped as structure;
- `twins`: a record of the parted edge or a divided end is copied onto
  the twin edge or the end's copy, unread, refusing
  `EdgeInFaceGap::TwinIncident` where the copy is incident to the other
  cell. A record naming a twin's `of` cell together with a face another
  parting rode in takes this path too, not the re-read.

This is the shape PR 8487 fixed on the face: a step that changes the
body and places records by hand. In the one carry it would read as a
lineage: a joined end `Substituted` by its kept vertex, the parted edge
and each divided end `Kept { copies: [twin] }` (a record lands on every
image, unread, as now), and the parting's face `Divided` as the re-read
states it.

Why PR 8487 did not take it:

- The structural drops need the lineage's `glued` consumption (a pair
  made one cell or incident is structure). The re-read does not use
  `glued` (no row needs it there, review mutant M4), so it would come
  back with a row that needs it.
- `TwinIncident` would become `CarryRefused { refusal: Pair }`, which
  is a different refusal class with its own rows.

Done when the parting's whole record rewrite is one `landings` call over
one lineage, and those two refusal classes are reconciled.

## 2026-12-06 — a fourth hand-kept list

`heldrecords/slit-pinch-records` (PR 8628) adds `coincident` to
`part_riders`: each line's two edges and the cites
`line_backing` found, recorded edge–edge after the re-read. It is a
fourth list beside `dropped`, `twins` and the fused ends, and its
incident-pair failure refuses `TwinIncident` as the twins' does. The one
`landings` call this row owes takes it too.

## 2026-12-27 — the rewrite is one function, run after each parting

`slit::over_parting` holds all of it: one parting, its joined ends, its drops, its
twins by hand, and its face's records by `landings` (`read_on_pieces`). A record that
names a twin's `of` and a face that another parting rode in is read on that face
at that parting now, no longer placed by hand. `coincident` is still added at the
end. What this row owes is unchanged, and is one call in one function.
