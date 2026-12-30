---
id: two-edges-that-leave-a-cones-apex-along-one-ray-are-undecided
kind: issue
title: two edges of a cone face that leave its apex along one ray are undecided, since a cone has no normal there
status: open
opened: 2026-12-26
priority: P3
cost: M
refs: [a-curved-faces-loop-that-crosses-itself-passes-tier-3, a-loop-that-meets-itself-where-no-normal-is-read-is-undecided]
---

Tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`) shows two
edges that leave a shared vertex along one ray apart by the side of the one
that the other keeps to, read across the edge within the face
(`keeps_a_side`, `crates/geom-brep/src/curve_pair/beside.rs`). Across is
the surface's normal by the edge's way (`curve_pair/on_face.rs`), and at a
cone's apex there is no normal. So a cone face with a cusp at its apex is
refused `LoopSelfMeetingUndecided` where the pair reader does not settle the
two edges.

**Measured on the pair alone** (2026-12-28, ε 1e-9): a ruling of a cone of
half angle 0.5 rad and a fitted cubic on the cone that leaves the ruling
along it, a metre long each, their azimuths apart by half the bend times the
square of the run.

| the shared end | bend 3 to 1e-3 rad/m² | read |
|---|---|---|
| the apex | every one | not shown apart |
| 1e-6 m up the ruling, 0.1 m, 1 m | every one | apart |

The rest of the class is read: on a cylinder, down to a bend that parts the
two by two escalations, and between two circles, or a circle and an ellipse,
that touch (`curve_pair/on_face_rows.rs`). A spline edge that has no image in
its face's chart has no normal read either, and `mint_pcurves` gives every
edge of a finished body one.

No body with a cusp at an apex has been built.

What would close it: the order of the two edges round the cone, which its
chart says at every point of them but the apex.
