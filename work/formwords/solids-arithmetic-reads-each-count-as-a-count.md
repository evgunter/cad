---
id: solids-arithmetic-reads-each-count-as-a-count
kind: issue
title: An assertion over solids(a) + solids(b) refuses: a measured count is bound as a scalar, not a count
status: open
opened: 2026-12-05
priority: P3
cost: M
---

Filed by the `formwords/empty-is-a-body` lane (review of PR 8254).

## Finding

`assert(solids(a) = 1)` holds and is violated as it should, but an
assertion over arithmetic of counts, `assert(solids(a) + solids(b) = 2)`,
fails the node with `PayloadExpr { what: "the assertion's value,",
source: CountExprInContinuousEval }` (seen on a probe over two blocks at
this branch's head).

The path:

- The assertion reads its value through `measure::observe`
  (`crates/editor-core/src/eval/mod.rs:6359`).
- A value that is arithmetic over measured outputs binds each output
  as `ParamValue::Continuous { dim, value }`
  (`crates/editor-core/src/eval/measure.rs:1433`, `:1437`), a count's
  output included, and evaluates the whole through `eval_var`
  (`crates/editor-core/src/eval/measure.rs:1454`).
- `eval_var` is the continuous evaluator, which refuses any `Count`
  node (`crates/editor-core/src/expr.rs:2215`, `:2216`).

A count read alone takes the exact path, `eval_var_count` then
`count_to_scalar` (`crates/editor-core/src/eval/measure.rs:1410`), so
only arithmetic over two or more counts refuses.

## Shape of a fix

Bind a measured count as `ParamValue::Count(n)` and evaluate a `Count`
value through `eval_var_count`. The measure holds its count as a scalar
(`T::count`, `crates/editor-core/src/eval/wire.rs:3037`), so the fix
needs the count kept exact beside it, or read again off the body, and
a row in `crates/editor-core/tests/empty_is_a_body.rs` asserting
`solids(a) + solids(b)` over two blocks holds at 2.

