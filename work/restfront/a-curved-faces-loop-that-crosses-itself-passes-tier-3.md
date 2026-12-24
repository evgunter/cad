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

**Evidence from SECTARMS' lane (2026-12-24).** A box with a pocket whose
mouth crosses itself, on a plane top and on a flat spline top, built by hand
through topo's Euler operators, passes `topo::finish` with a volume on both.
STEP import refuses both, `UnrecordedContact`, from the census it runs after
tier 3. A curved spline face has not been tried. The loop on a spline surface
stays here with the rest, by agreement with them.
