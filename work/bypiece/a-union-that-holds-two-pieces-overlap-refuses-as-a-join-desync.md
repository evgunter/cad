---
id: a-union-that-holds-two-pieces-overlap-refuses-as-a-join-desync
kind: issue
title: "A union whose tool covers the place where two pieces overlap refuses JoinDesync, and does not say that the pieces overlap"
status: open
opened: 2026-12-26
priority: P2
---

`(x ⊔ y) ∪ t`, two crossed bars and a block that holds their crossing. The rule
refuses a union that makes one solid of two overlapping pieces
(`crates/topo/README.md`, `[topo.one-run]`), as `SolidsOverlap`, which names the
two and says what to do. That is asked once the run has built. Here the run
refuses first, `JoinDesync`, whose text reads as a defect of the kernel's and
names nothing of the author's. A document reaches it; pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_union_of_the_crossed_bars_refuses_where_it_fuses_both_and_builds_where_it_reaches_one`).
`topo::boolean_by_solid` names the two bars in the same scene.

## The cure

Where the run of a union has refused, and an operand holds two solids that
overlap and that the other operand meets, say the overlap in place of the run's
refusal. It is asked after a refusal only (`ops::fuses_no_overlap`, whose `Err`
arm asks today only of a pair that the run itself refused), so no union that
builds pays for it.

One thing to settle: a box that reaches both pieces does not show that `t` meets
both. Where that is not shown, the run's own refusal stands.

## Done when

The pinned row says `SolidsOverlap` and names the bars, and a union that refuses
for a reason of its own, beside an overlap that it does not touch, still gives
that reason.
