---
id: two-segments-ends-refuse-ahead-of-a-later-end-that-meets
kind: issue
title: two segments' meeting refuses on an end in band ahead of a later end that decides they meet
status: open
opened: 2026-12-25
priority: P2
cost: E
---


## Finding

(SMOOTH, from main's red lint gate `escalation-question-marks.sh` at
`0a50815d4e9`, after PR 11042.) `census::line_segments_meet`
(`crates/topo/src/census.rs`) asks whether two segments meet. It reads each
end against the ends of the other, then each end against the other's
interior, then the two interiors, and returns the first reading that the
band does not call. The end-on-interior loop does so by `?`:

    if on_edge_interior_reading(q, e, band)?.is_some() {

So an end in band refuses the question where a later end lies definitely on
the other segment, which answers it. The end-on-end loop above it returns
early in the same way, by a match that the gate does not see. Its one
production caller is the loft's stacking check
(`crates/sweep/src/loft/stacking.rs`), which refuses there.

This was read, not measured: no input that shows it has been built. The rule
is in `geom_core::ladder::climb`, which keeps what it passes over and ranks
it. The site carries the gate's `hand-rolled` marker, naming this row.

**Done when** the readings climb (any that meets answers), or it is shown
that no input reaches the difference and the marker says so.
