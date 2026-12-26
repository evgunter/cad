---
id: the-s-duct-is-swept-along-its-own-two-arcs
kind: unit
title: The s_duct samples its two arcs at 17 points and sweeps along a spline through them; no scene uses Node::Path or Node::Sweep
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/skinned.rs`'s `s_duct` is two quarter arcs, sampled by hand and fitted. `path_sweep` with two opposed `PathLeg::Turn`s sweeps the arcs themselves, and so do a document's `Node::Path` and `Node::Sweep`, which no scene uses. The Python test of this stop already sweeps the arcs. `twisted_duct` keeps the fitted sweep on show.

`demos/tour/src/lily.rs`'s `leaf` is the same: one arc, sampled at 9 points. The scene's "the lattice authors no open chain" gap comment is stale for documents (`pncad::profile::OpenPath`).

## The lily's half (2026-12-26, `demos/lily`)

Done: `SweptLeaf::build` sweeps the leaf's section by `path_sweep` along one `PathLeg::Turn`, and its two walls are exact tori. `lily.rs` has no "open chain" gap comment to correct. What is left of this row is `skinned.rs`.
