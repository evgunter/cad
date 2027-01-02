---
id: main-red-a-sliver-refuses-on-its-tube-where-the-row-expects-near-tangent
kind: issue
title: main red (slow set): a sliver at a band of 1e-6 escalates on its tube where the row expects a near-tangent refusal
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-27
---

`geom-brep::all` `m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent`
(`crates/geom-brep/tests/m5_pr7_ssi.rs:6479`), at its own band of 1e-6. For the pair β = 3, g = 1e-3 it expects the march's step refused in
the band over a tube that straddles (`MarchStepInBand` over `TubeStraddles`). It reads `CertificateEscalated { limb: Tube, .. }` on
`SectionLimbRead::TubeTransversalityStraddle`, over [−2.49e-3, 2.88e-4].

It fails on main `39e90ddc6f2` at the default ε, and in the same words in a run of the crate's whole slow set on PR 11731's branch. The pair still refuses. Not looked for: which merge turned it. The row's comment says that an older trace refused on
the tube itself, so the route may only have moved back.

## Closed (GREEN, lane B, round 12)

Red at every ε on main `8d9204a1f14` (run locally), in the row's words. Bisected locally to ONEROUND's PR 11605 (`33a3f5633c1`, the march's settle given 64 corrections and a target in place; green at `4135d15b0cb` just before it), the same merge as the far quadric pair's. Not re-blessed, since the PR does not mention the row. Pinned at every ε at main's reading on ONEROUND's `a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605` (P2). None of it traces to nearpoint.
