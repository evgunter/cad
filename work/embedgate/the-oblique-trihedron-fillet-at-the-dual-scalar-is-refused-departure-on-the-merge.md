---
id: the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge
kind: issue
title: The oblique trihedron's fillet at the dual scalar is refused Departure at rest on main's merge, green on both parents
status: dispatched
opened: 2026-12-21
priority: P1
cost: M
branch: embedgate/oblique-trihedron-departure
---


## Finding

`sweep::all general_circle_octant_dual::the_oblique_trihedron_fillets_at_the_dual_scalar`
(`crates/sweep/tests/general_circle_octant_dual.rs:98`) is red at every ε
on EMBEDGATE's merge of main into the gate (PR 9689, CI kernel job
156425260579): "the oblique trihedron fillets at a dual: BlendRefusal {
Fillet, NotFinished { EmbeddingUncertified { Uncertified { 7v1, 14v7,
Vertex(20v1), Departure } } } }". It passes on both parents, run locally
at dev: main `1f6c5958fc` in 0.8 s and the gate `c4175e1de3` in 0.2 s;
PR 9561's kernel job had it green. So it is a gate×main interaction.

It is not PR 9557's routing of a vertex-only pair
(`a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it`):
with the gate's routing condition put back on the merge it is still red.

**Not the dual's `operand: None` either** (tested 2026-12-21). The `f64`
twin of the same fillet,
`sweep::all m5_pr12_fix_pass::f4_an_oblique_trihedron_builds_and_passes_tier_3`
(slow set, `crates/sweep/tests/m5_pr12_fix_pass.rs:231`), is refused the
same way on the merge, locally at dev in 37 s: `Uncertified { 7v1, 14v7,
Vertex(20v1), Departure }`. The `f64` lane never reaches `OverBase`, so the
merge's `operand: None` at a dual is not the cause. Both refuse a pair of
faces sharing the vertex `20v1` alone, at the fillet's corner. Whether the
`f64` twin is green on the gate tip was not run.

## Fix

Read the departure at `7v1 × 14v7` beside `20v1` on the `f64` twin, the
cheaper of the two: which arm refuses it, and what of main's merged since
2026-12-17 it reads differently from the gate's.
