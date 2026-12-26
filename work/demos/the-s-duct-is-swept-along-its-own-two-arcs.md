---
id: the-s-duct-is-swept-along-its-own-two-arcs
kind: unit
title: The lily's leaf samples its one arc at 9 points and sweeps along a spline through them (the s_duct now sweeps its own two arcs)
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/skinned.rs`'s `s_duct` is two quarter arcs, sampled by hand and fitted. `path_sweep` with two opposed `PathLeg::Turn`s sweeps the arcs themselves, and so do a document's `Node::Path` and `Node::Sweep`, which no scene uses. The Python test of this stop already sweeps the arcs. `twisted_duct` keeps the fitted sweep on show.

`demos/tour/src/lily.rs`'s `leaf` is the same: one arc, sampled at 9 points. The scene's "the lattice authors no open chain" gap comment is stale for documents (`pncad::profile::OpenPath`).

## Done: the s_duct (2026-12-26)

`skinned.rs`'s `s_duct` is a document: a square, a `Node::Path` of two
`arc_to(End)` legs and a `Node::Sweep` along it. Its volume and area are
held to Pappus's closed forms, and it is in the gallery. The document was
taken over `path_sweep`, whose `PathLeg::Turn` wants each arc's axis and
signed angle in the section's coordinates, where a path is drawn by its
points. `twisted_duct` holds what was said of the fitted sweep.

The narration above the scenes no longer borrows its arc from a closed loop
either: `Open … .end(tol)` authors the open chain.

What is left is `demos/tour/src/lily.rs`: `leaf`, and its gap comment.
