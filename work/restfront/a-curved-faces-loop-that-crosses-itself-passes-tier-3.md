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
wall whose loop passes through one of its own vertices. No body reaching
it from a verb is known.

**Part of this is SECTARMS'** (2026-12-24): a face on a spline surface whose
loop crosses itself in the chart, which they build with their ring reader
(`work/sectarms/`, PR 10291). What stays here is the arm for the other
curved surfaces.
