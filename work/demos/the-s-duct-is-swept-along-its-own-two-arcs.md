---
id: the-s-duct-is-swept-along-its-own-two-arcs
kind: unit
title: The lily's leaf samples its one arc at 9 points and sweeps along a spline through them (the s_duct now sweeps its own two arcs)
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/skinned.rs`'s `s_duct` is two quarter arcs, sampled by hand and fitted. `path_sweep` with two opposed `PathLeg::Turn`s sweeps the arcs themselves, and so do a document's `Node::Path` and `Node::Sweep`, which no scene uses. The Python test of this stop already sweeps the arcs. `twisted_duct` keeps the fitted sweep on show.

`demos/tour/src/lily.rs`'s `leaf` is the same: one arc, sampled at 9 points. The scene's "the lattice authors no open chain" gap comment is stale for documents (`pncad::profile::OpenPath`).

## Read 2026-12-26 (nothing run)

What goes with the sampled path in `demos/tour/src/skinned.rs`: the start frame. It is taken from the interpolant's own tangent (`frame_across`) because, by the comment there, that tangent is about 1.3e-3 rad off +z. The two exact arcs start along +z, so that workaround and its comment go too.
The arcs as the comment states them: radius `S_R`, two opposed quarter turns in the world `x = 0` plane, tangent +z, +y, +z. `PathLeg::Turn` (`crates/sweep/src/path_sweep.rs`) takes its axis in SECTION coordinates and a signed angle, so the two legs differ in the side of the axis and the sign.
In `lily.rs`, `leaf` keeps one width from base to tip (its own doc says so), so it is one `Turn` about an axis `len / curl` away. The long leaf (`leaf_a`) is a loft whose sections taper and roll, and `path_sweep` carries one section, so `leaf_a` stays a loft.
Other text that names the sampled spine and may need a look: `crates/sweep/tests/s393_start_frame_door.rs` and the "s_duct oracle" rows of `crates/geom/tests/curves/compose.rs`, which cite the demo's sampled path as their subject.

## The lily's half (2026-12-26, `demos/lily`)

Done: `SweptLeaf::build` sweeps the leaf's section by `path_sweep` along one `PathLeg::Turn`, and its two walls are exact tori. `lily.rs` has no "open chain" gap comment to correct.

## Done: the s_duct (2026-12-26)

`skinned.rs`'s `s_duct` is a document: a square, a `Node::Path` of two
`arc_to(End)` legs and a `Node::Sweep` along it. Its volume and area are
held to Pappus's closed forms, and it is in the gallery. The document was
taken over `path_sweep`, whose `PathLeg::Turn` wants each arc's axis and
signed angle in the section's coordinates, where a path is drawn by its
points. `twisted_duct` holds what was said of the fitted sweep.

The narration above the scenes no longer borrows its arc from a closed loop
either: `Open … .end(tol)` authors the open chain.
