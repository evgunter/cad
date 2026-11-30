---
id: a-seam-pair-near-a-node-at-a-shallow-angle-faults-at-the-split-edges-end
kind: issue
title: Two seams near a node of a shallow equal pair, neither through it: A∩B ends in CrossingInsertion(DescriptionUncertified), a kernel fault, where B∩A refuses Containment
status: open
opened: 2026-11-30
priority: P2
---


Found by the second review of TANG U2b (PR 7886), filed by the lane.

**What.** Two unit rods, `profile::circle` extruded, axes meeting at
`θ = 0.05`, A spun about its axis by `−0.4·zero` and B by `+0.7·zero`
(`zero` the band's zero), so that both seams stand near a node of the
section and neither passes through it. At ε 1e-9:

- `intersect(A, B)`: `CrossingInsertion { operand: B, source:
  DescriptionUncertified { error: Escalated { check: EndpointEnd, .. ,
  predicate: "carrier_endpoint_end", margin 1.1e-9 in (1e-9, 1e-8) } } }`.
  `BooleanError::refusal` classes `CrossingInsertion` as an abort
  (`crates/topo/src/boolean/mod.rs`, the `Err(Aborts)` arm): a kernel
  fault, not a refusal.
- `intersect(B, A)`: `Escalated { Containment(Loop(Boundary)) }`,
  predicate `bool_contact_edge`, margin 1.4e-9.

The reviewer measured the same at ε 1e-6 and 1e-12, at radii 0.37, 1
and 3, and identically on PR 7886's merge base, so the unit did not
introduce it.

**Why it is a defect.** The pose is in the band and should refuse typed
in both orders. In the A, B order the sweep splits B's edge at a point
whose distance from the edge's end is in the band, and the split
piece's description then fails its own certification
(`crates/topo/src/boolean/reduce.rs`, the insertion that raises
`CrossingInsertion`): a decision the split did not take before
mutating.

**Done when** the pose refuses typed in both operand orders (the kinds
agreeing), pinned by a row at the three ε.
