---
id: a-ruled-vase-whose-ring-turns-does-not-re-import
kind: issue
title: A ruled vase whose middle section's sides turn, exported by us, does not come back: the importer builds no section of two spline walls where they are tangent
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by a review of PR 10888. No loft that main built before that PR has
such an edge, so no file that came back stopped doing so.

**The input.** A circle of six arcs, a hexagon and a square of six
vertices, all started at -135°, a unit apart, lofted at v-degree 1. At a
hexagon of radius 1.0 or 1.1 its sides turn from convex to concave between
the slab below and the slab above, so each such side is two edges with a
vertex where the two walls lie flat. At 0.5, 0.7, 0.9 and 1.6 none turns.

**What happens.** The ones with no turn go out and come back. The other two
refuse `StepImportError::NotYetSupported` at one of the pieces: the section
of the two spline walls "touches or runs along a side, or passes through a
corner, which the kernel does not yet construct", the lane of
`work/importgate/an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses.md`.
The section is a side of both walls, and at the turn the two are tangent.

A seam that turns between two walls of one slab does come back
(`crates/step-import/tests/a_turned_seam_round_trips.rs`).

**Held by** `a_ruled_vase_whose_ring_turns_comes_back`
(`crates/step-import/tests/a_ruled_vase_comes_back.rs`), which pins the
refusal and goes red when it is gone.

**Done when** both come back with their edges and their volume.

**At ε 1e-6 the test is red on main, on a vase with no turn** (2026-12-26,
`2fbbdaef7aa`, found by `importgate/marched-results`). The hexagon of 0.5 refuses
at a vertex: "face #268's surface along edge #134: the surface has no normal where
its root is sought: the sine there is no number", the lane of
`a-vertex-only-a-spline-wall-fixes-refuses-not-yet-supported`. At 1e-9
the test passes.
