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
`crates/sweep/tests/`). An offset has the same limit. So has a round wall,
drafted into a cone, where a round hole crosses it: a cone and a cylinder on
two axes are traced too.

**At `f64` a torus is not always decided.** The review of PR 11527 drafted a
wall across a torus in 22 sound poses, and 5 refused as
`DraftError::InterferenceUncertified`: the wall and the torus's face, which
meet along the new rim, are asked of the clearance engine
(`faces_stand_apart`, `crates/topo/src/draft.rs`), and it runs out of
pieces.

It is P3 since a document drafts at `f64`, where most poses are served.
Done when `Interval` traces the two, and `f64` decides those poses.
