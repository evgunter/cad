---
id: a-low-spline-arch-is-recognised-as-a-vast-circle-and-its-edge-refused-off-it
kind: issue
title: A spline edge arching a few ε over metres is recognised as a circle hundreds of kilometres in radius, and the import refuses the edge as off it
status: open
opened: 2026-12-23
priority: P1
---

## Finding

At ε 1e-6, a clamped quartic edge from `(0, 0, 0)` to `(4, 0, 0)` with
heights `4h·u(1 − u)`, `h = 5 ε`, is refused at import:

    Interpretation { id: 43, refusal: EvidenceMiss {
        reading: "step_edge_on_description", miss: 247213.59… },
        file: FileCoincidence { eps_in: 1e-6 } }

Seen on PR 9885's branch, in a slotted block whose slot closes along that
edge (`crates/step-import/tests/a_blade_over_a_floor.rs`, `closed(arch(h))`;
the row now uses a shape that avoids it). At ε 1e-9 the same body, scaled
with ε, imports. No line of the change touches the importer.

**Not traced.** A circle through the two ends and the arch's top has a
radius of `4²/(8h) = 4e5` m, the size of the miss, so the likely reading is
that recognition fits that circle within `ε_in`, and `on_built.rs` then
holds the edge to a description hundreds of kilometres off it. The refusal
is loud, so nothing wrong is built.

## Fix

Trace which reading adopts the carrier. A fit whose radius the session box
cannot hold should not be adopted over the spline the file states.
