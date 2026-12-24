---
id: a-rational-arcs-crease-walk-halves-apart-at-f64-and-over-a-box
kind: issue
title: The crease walk of a rational arc halves its span at f64 where it does not over a point box, so the two lanes record apart
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found while pinning that a split arc's children record alike at the two
scalars (SECT,
`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`).

Check 4's crease walk (`crates/geom-brep/src/edge_wedge.rs`, the
`wedge_chart_span` row) decides `carried - turn` over a span and halves
the span where the answer is no. On the flat unit quarter circle between
the cylinder `ρ = 1` and the plane `z = 0`, stored as **two** rational
quadratic sub-arcs over `[0, 1]`, the edge over `[0, 0.5001]` records 73
verdicts at `f64` and 61 at a point `Interval`: twelve first readings are
negative at `f64` and positive over the box. Stored as eight sub-arcs, its
pieces over `[0, 0.3751]` and `[0.3751, 1]` record alike.

Both walks end certified, so no wrong answer is known. The subdivision
driver certifies a leaf on the two lanes' records being equal, so where
such an edge is in a document the leaf would be halved for nothing. Which
enclosure is the wider one, and why it is the `f64` one, was not read.

To reproduce: `a_split_child_reads_its_parents_proof_and_records_alike_at_both_scalars`
(`crates/geom-brep/tests/analytic_rung3_certificate.rs`) with `bulged(2, 0.0)`
for `bulged(8, 0.0)` and a split at `0.5001`.
