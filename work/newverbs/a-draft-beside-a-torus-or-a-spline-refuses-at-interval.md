---
id: a-draft-beside-a-torus-or-a-spline-refuses-at-interval
kind: issue
title: A draft of a wall that crosses a torus or a spline refuses at Interval
status: open
opened: 2026-12-26
priority: P3
cost: M
---


A turned plane cuts a torus or a spline face in a curve that has no closed
form, so the section is traced (`section_marches`,
`crates/topo/src/offset_derive.rs`), and only `f64` has the trace. At
`Interval` the draft refuses as `DraftError::NeighbourUnserved` with
`NeighbourLimit::Scalar` and offers `f64`
(`draft_curved_neighbours::a_ring_shaped_groove_refuses_at_interval_by_the_scalar`,
`crates/sweep/tests/`). An offset has the same limit.

It is P3 since a document drafts at `f64`. Done when `Interval` traces the
two.
