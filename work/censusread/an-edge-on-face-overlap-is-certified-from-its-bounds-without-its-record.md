---
id: an-edge-on-face-overlap-is-certified-from-its-bounds-without-its-record
kind: issue
title: An edge-on-face overlap is certified from its two backed bounds, without the edge–face record
status: open
opened: 2026-12-21
---


An edge lying in a face's interior is an edge-on-face overlap. The
census lane that reads one (`ef_overlap_lane`,
`crates/topo/src/census.rs:4753-4778` at main 2982b609dd) certifies the
overlap when both of its bounds are backed: the edge's own vertices,
a boundary vertex resting on it, or a boundary crossing
(`census.rs:239-262`). It raises `UnrecordedContact` only where a
bound is not backed. It never asks whether an edge–face record states
the overlap itself. Where the bounds are backed it goes on to
`edge_in_own_face`, which reads a different question.

The README asks for more. "Touching is always recorded"
(`crates/topo/README.md:1117` and on) means every pair whose
interiors meet is recorded, "an edge lying in a face … included",
and "a missing bounding record is an unbacked contact, never
inferred". By that reading, a slit whose two ends are recorded on
the face, but whose run across the face's interior no record states,
is blessed by this lane rather than named. The edge–edge lane does
demand its own record (`ee_collinear_lane`, about `census.rs:7043-7080`).

Where this came up: a design fork on EMBEDGATE's vertex-alone
coincidence (2026-12-21) proposes that an edge with no rest be handed
to the census's readings and be told unrecorded where no record
states it. With this lane as it stands, the untied slit rows in
`crates/topo/src/record_ties.rs` (on `embedgate/gate`) would be
confirmed, not told.

Not yet checked:
- whether the module doc's "backs no event of its own" (`census.rs:233-236`)
  means the omission is deliberate, so that the backed bounds are taken as
  the record by design;
- which ops record an edge lying in a face, and whether any rely on the
  lane accepting backed bounds alone.

What would settle it: read the lane against the README's records
sentence. Then either the lane demands the edge–face record, with a row
(an untied slit with recorded ends reads `UnrecordedContact`), or the
README says why backed bounds suffice.
