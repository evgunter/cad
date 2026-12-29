---
id: the-least-squares-solves-answer-ok-on-a-non-finite-right-hand-side
kind: issue
title: The least-squares solves answer Ok with NaN on a non-finite right-hand side, where their module doc promises a refusal
status: open
opened: 2026-12-25
priority: P4
cost: E
---


The module doc of `crates/geom-core/src/linalg/lsq.rs` ("Totality", line
28) says that "non-finite input reaches the pivot tests as NaN and
refuses there". That holds for the matrix only. The right-hand side
never enters a pivot: `solve_normal` accumulates `H = Aᵀb` beside
`G = AᵀA` and tests only `G`'s pivots, and `check_rhs` checks shapes. So
`solve_normal(&[[1.0], [1.0]], &[[NaN], [1.0]])` answers `Ok([[NaN]])`.
`solve_square` tests only the matrix's pivots likewise. The test
`poisoned_input_refuses_rather_than_answering` poisons only `a`.

**No wrong answer today.** The one production caller, the refit in
`crates/geom/src/curves/fit.rs:1295`, refuses non-finite points before it
builds the system, and its `!(refit_bound <= tolerance)` keeps the
certified curve where the refit's bound is NaN.

**Repair.** Refuse a non-finite right-hand side in `check_rhs` with a
typed `LsqError` naming its row, and add the poisoned `b` to the test at
both solves. (Finite input that overflows in `Aᵀb` still answers
non-finite, so the doc should say which it promises.) Found by reading,
and nothing was run.
