---
id: a-teapot-union-refuses-departure-at-rest-at-1e-12-so-the-tour-walk-stops
kind: issue
title: The tour's teapot union refuses Uncertified Departure at rest at ε 1e-12, so the tour walk at 1e-12 stops
status: open
opened: 2026-12-20
priority: P2
cost: E
---

## Finding

`demo-tour::all eps_regression::tour_runs_green_at_eps_1e_12` is red in
PR 9561's CI on head `a666bdfbe3` (run 50244822523), `demos (tour walk at eps 1e-12)` job 154966698030. `demo-tour
<outdir>` panics at `demos/tour/src/teapot.rs:1182` (node ordinal 222,
"evaluated to a body"): the Boolean is refused `ResultInvalid
{ EmbeddingUncertified { Uncertified { a: 10v3, b: 12v3, shared: Edge(13v3),
arm: Departure } } }`.

It is gate-carried by kind: `EmbeddingUncertified` exists only on the
gate, and no `crates/` file of main `2bc8597ba0` has it. It was not run on
the gate alone, because the walk takes about 23 min. No gate PR ran the
demos' tests before 9561.

## Fix

Name the teapot union at ordinal 222 and the pair `10v3` / `12v3` across
`13v3`, and attach it to the EMBEDCORNER departure row that owns that
shape, or keep this row.
