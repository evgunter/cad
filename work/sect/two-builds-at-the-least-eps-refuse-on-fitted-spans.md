---
id: two-builds-at-the-least-eps-refuse-on-fitted-spans
kind: issue
title: At 1.37e-12 a torus cut by a rod, and a brick moved onto a cut, refuse on fitted spans where main answered
status: open
opened: 2026-12-27
priority: P3
cost: M
---

Left by PR 11224 (`a-fitted-section-holds-a-span-for-every-step-of-its-march`).
Both are at ε 1.37e-12 only, the least the kernel is run at, and neither is a
wrong answer.

1. **A torus cut by a rod refuses, and built on main** (21a0932144).
   `a_torus_cut_by_a_rod`,
   `crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`. The minted
   edge's hull reads 1.3747e-12 against a zero of 1.37e-12, in band by 0.3 %
   (`Incidence`, `HullValue`). It is the same number with the samples halved
   to the fit's need before the fit, so it is no miss between samples.
2. **A brick moved 0.97 ε onto a cut face refuses by another name.**
   `a_brick_moved_onto_a_cut_whose_edge_is_not_shown_one_arc_is_a_limit`,
   `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`. Main
   says `Escalated`, by a containment read in the band; this says
   `OneRecordUncertified`, the tube over a short edge not shown one arc
   (`TubeNotOneArc`, `Short`), which is what both say at 1e-9 and 1e-6.

Run either with `CAD_TOLERANCE_EPS=1.37e-12`.

## Done when

The first builds at its volume, and the second's row says which refusal is
right at that ε and why.
