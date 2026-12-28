---
id: a-curved-faces-loop-that-crosses-itself-passes-tier-3
kind: issue
title: tier 3's self-meeting arm reads no loop of a face on a curved surface
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges, validate-tier3-curved-boundary-containment]
---

Split from `the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges`,
which keeps the planar half.

Tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`, called from
`loop_crossing_errors` in `crates/topo/src/validate.rs`) runs on planes
alone. DESIGN `[topology.tiers]`, "one region per face", states the rule
for every face. `validate-tier3-curved-boundary-containment` named this
half and is closed (PR 6163, the region arm), which reads a loop's side
and not whether it meets itself away from a shared vertex.

What would close it: the sector reading about the surface's normal at the
meeting, which the corner arm already does at a pinch. A row: a cylinder
wall whose loop passes through one of its own vertices. A verb has made
such a body (the note of 2026-12-25 below).

**Part of this is SECTARMS'** (2026-12-24): a face on a spline surface whose
loop crosses itself in the chart, which they build with their ring reader
(`work/sectarms/`, PR 10291). What stays here is the arm for the other
curved surfaces.

- 2026-12-25 — **A verb reached it.** A triangular prism's whole top rim,
  filleted past the triangle's incircle, built until `band/round-rim-corner-carve`
  closed that at the blend
  (`a-triangles-whole-rim-filleted-past-its-incircle-builds-a-body-that-no-mesh-accepts`):
  each of the three bands is a face on a cylinder whose trim ran backwards,
  so its two seams crossed, and `validate_geometric` accepted the body where
  the mesh refused it. The chamfer of the same rim, whose bands are planes,
  was refused at the finish by this arm. The right triangle with legs of 1,
  1.5 high, at a radius of 0.3 is the witness: take out
  `closing::stay_open`'s call in `blend/surgery.rs` and it builds.
  BAND's orchestrator would rank this row P1 on that evidence: the check that
  should have caught a wrong body said nothing of it.
