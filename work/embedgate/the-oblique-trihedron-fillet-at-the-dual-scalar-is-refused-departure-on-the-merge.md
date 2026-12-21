---
id: the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge
kind: issue
title: The oblique trihedron's fillet at the dual scalar is refused Departure at rest on main's merge, green on both parents
status: open
opened: 2026-12-21
priority: P1
cost: M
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

**First suspect, the merge's own resolution.** Main's dual pair
(`crates/topo/src/over_base.rs`) holds a finished body at the base scalar
beside the dual body. The gate's `FinishedBody::operand` and
`LeafBody::operand` (a finished arrival's embedding facts, whose solids the
gate asks none of the pairs of) were answered `None` at the pair, and the
copy's `Arrivals.whole` left empty, so the base's gate asks every pair of a
dual's arrivals, where at `f64` it would carry a finished arrival whole. A
fillet at a dual grafts finished arrivals, so the gate now asks the pair at
`20v1` that the `f64` lane carries. Untested.

## Fix

Run the fillet at `f64` on the merge: if it builds there, the dual's
`operand: None` is the cause, and the pair wants the base's operand carried
across (a design of the dual's embedding facts) or the gate's departure
reading to certify `7v1 × 14v7` at `20v1`.
