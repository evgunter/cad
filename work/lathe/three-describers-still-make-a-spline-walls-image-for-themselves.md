---
id: three-describers-still-make-a-spline-walls-image-for-themselves
kind: issue
title: Three describers still make an edge's image on a spline wall for themselves, and the finish makes it again
status: open
opened: 2026-12-27
priority: P3
cost: E
---


`describe_minted_edges` (`crates/topo/src/boolean/ops.rs`) completes the
spline faces beside its edges before it describes them, so that each fitted
image is made and proved once. Three other callers of `describe_edges` do
not, so a cut edge's image on a spline wall can still be made twice there:

- the edges that a parting mints (`crates/topo/src/boolean/slit.rs`);
- the boundaries that the merge door keeps;
- a split by a plane, at its merge's kept boundary
  (`crates/topo/src/splitting/finish.rs`).

Seen by the review of PR 11775, by reading. Not measured: whether any of them
meets a spline wall often enough to matter. The door to call first is
`complete_faces_beside`.
