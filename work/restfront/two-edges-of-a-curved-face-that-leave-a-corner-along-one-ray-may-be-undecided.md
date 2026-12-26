---
id: two-edges-of-a-curved-face-that-leave-a-corner-along-one-ray-may-be-undecided
kind: issue
title: two edges of a curved face that leave a shared corner along one ray are undecided where the pair reader does not settle them
status: open
opened: 2026-12-26
priority: P3
cost: M
refs: [a-curved-faces-loop-that-crosses-itself-passes-tier-3, a-kiss-of-two-smooth-splines-on-one-loop-is-undecided]
---

Tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`) reads two
edges that share a vertex through `geom_brep::curve_pair::meet`, and where
that refuses it asks whether they stand apart past the vertex
(`curve_pair::apart_past_ends`). Of two edges that leave it along one ray,
the reading that shows this is `keeps_a_side`
(`crates/geom-brep/src/curve_pair/beside.rs`), which asks on which side of
the one the other stays, and a side is a side in a plane. Off a plane it is
not asked, so the loop is refused `LoopSelfMeetingUndecided` though its two
edges may part at once.

No body in the suites of topo, sweep, step-import and editor-core reaches
it at ε 1e-6, 1e-9 or 1.37e-12, the slow set included: the pairs of a curved
face that touch along a ray at a corner are pairs that `meet` settles.

What would close it: the side read about the surface's normal along the
stretch, on a stretch short enough that the surface is flat within the band,
or the two edges' images in the chart, which lie in one plane.

A row: two edges on a cylinder that leave a vertex along one ray, one a
tilted section's ellipse and the other a spline a little more bent.
