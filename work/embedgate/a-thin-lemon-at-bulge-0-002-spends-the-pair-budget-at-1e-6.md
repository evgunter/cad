---
id: a-thin-lemon-at-bulge-0-002-spends-the-pair-budget-at-1e-6
kind: issue
title: A thin lemon revolve at bulge 0.002 refuses at rest at ε 1e-6 on the pair budget, where its row expects a refusal only at 1e-12
status: open
opened: 2026-12-20
priority: P2
cost: E
---

## Finding

`mesh::all a_thin_lemons_poles_are_its_rows::a_thin_lemon_meshes_at_its_poles`
(`crates/mesh/tests/a_thin_lemons_poles_are_its_rows.rs:53`) is red at ε
1e-6 in PR 9561's CI on head `a666bdfbe3` (run 50244822523), `test (app)` job 154966697977. Bulge 0.002's revolve is
refused `EmbeddingUncertified { Budget { Pairs { 65536 }, a: 2v1, b: 3v1 } }`.
The row pins a refusal only at 1e-12.

It is gate-carried. It fails the same way locally on gate `10dca666b7` at
1e-6 (182 s).

## Fix

Trace the pair `2v1` / `3v1`, the lemon's two pole-adjacent faces, and
attach it to the budget row that owns that shape
(`work/embedwalk/two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget.md`
is the nearest), or widen the pin to 1e-6 with the reason.
