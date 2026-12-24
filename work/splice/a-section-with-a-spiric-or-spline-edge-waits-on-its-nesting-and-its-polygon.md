---
id: a-section-with-a-spiric-or-spline-edge-waits-on-its-nesting-and-its-polygon
kind: issue
title: "The split's join refuses a spiric or spline section edge, latent behind the carrier gate: past the gate, the nesting decides no pair with one and a section polygon states none"
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Filed with PR 10664, 2026-12-24. The refusal itself is older: PR 6437
(`section-area-skips-a-spiric-or-nurbs-section-edge`) made it in place of
an area that skipped such an edge.

**No body gets there today, so this is latent (P3).** The split's carrier
gate (`crates/topo/src/splitting/classify.rs`, `carrier_gate`) refuses a
spline edge, a spline face and a torus face that the plane may meet, and a
spiric edge bounds a torus face. So a cut that would leave such an edge on a
section's loop refuses at the gate, as `CurvedBooleanUnsupported` or
`CurvedEdgeUnsupported`
(`crates/topo/tests/review_m3_pr3_consumer.rs`,
`a_spline_section_edge_never_reaches_the_join`). The arm behind it is
`JoinError::RunEdgeCarrierUnsupported` in
`crates/topo/src/splitting/join.rs`, `readable_loops`.

**What the arm does not wait for.** The way such a loop turns is read by the
one reader (`crates/topo/src/loop_winding.rs`), and the join asks nothing of
a section's area.

**Owed**, in order, all in `crates/topo/src/splitting/`:

1. The gate admits such a face or edge, which needs the split's arms for its
   crossings and its section (`classify::armed`).
2. `section_loops::outlines_disjoint` decides a pair of loops where one has a
   spiric, spline or periodic edge. Until then a hole beside such an outline
   is placed nowhere.
3. `section::SectionEdge` gets an arm for such a curve, beside the segment
   and the conic arc, so that a section query can state the polygon.

Then the arm of `readable_loops` goes, with a row that splits a body on such
a section and one that measures the section.
