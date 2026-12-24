---
id: an-edge-on-face-overlap-is-certified-from-its-bounds-without-its-record
kind: issue
title: An edge-on-face overlap is certified from its two backed bounds, without the edge–face record
status: open
opened: 2026-12-21
priority: P2
cost: M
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

## Evidence: between two solids the backed run is read only through its bounds (2026-12-22)

From HONEONE's `arm-twos-line-touches-are-read-by-the-touch-analysis-where-pass-five-reads-the-wedges`
(branch `honeone/arm-two-reads-the-wedges`), which asked whether a
RECORDED edge-in-face overlap between two solids is read for sides
anywhere. Read on that branch:

- `ef_overlap_lane` on a backed cell calls `edge_in_own_face`, which
  answers `None` for an edge and a face of two solids: no finding.
- Arm 2 (`sweep_cross_solid_backstop`) reads as sites the `vf` and `vv`
  records and every point two solids share a key at (its `recorded` and
  `shared`), never a vertex-on-edge or edge–edge record.
- So the run's sides are read through its bounds where a bound is a
  vertex-on-face or vertex–vertex record or a shared key (the whole link
  there holds the edge's two faces, and on planar faces the edge's wedge
  is the same all along it), and nowhere where both bounds are a face
  vertex recorded on the edge (`ef_bound_backed`'s `ve_recorded` arm) or a
  boundary crossing (its `CutAt::Crossing` arm). No body has been built
  that reaches the second case with no pierce or vertex inside to refuse
  the pair another way.

The options, which this row's own question decides between:

1. The lane demands the edge–face record (this row's first answer).
   A recorded run is then a record arm 2 can read as a site, as it reads
   `vf` and `vv` ones: `TouchSite::EdgeInFace` already reads it,
   by `edge_in_face_sides` cell by cell.
2. Backed bounds suffice (the README says why), and the backed run is
   read for sides where it is certified, as pass 5 reads a certified
   collinear pair inline: `edge_in_face_sides` without the same-solid
   gate, with a finding for two solids (none fits today:
   `FaceThroughEdgeWedge` is "of its own solid", and arm 2's decided
   one, `TouchInterference`, is arm 2's to push).
3. Arm 2 reads vertex-on-edge and edge–edge crossing records as sites
   too, which reads the run at its bounds whatever backs them, and moves
   every two-solid body carrying such records.

- 2026-12-24 — P2, cost M, where it had no band: the README says that every touch is recorded, and this lane accepts one without its record. Whether that is by design is the first question.
