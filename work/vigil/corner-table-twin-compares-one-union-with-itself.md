---
id: corner-table-twin-compares-one-union-with-itself
kind: issue
title: corner_table's undeclared-is-declared row calls the same union twice, so it checks determinism only
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

`undeclared_corner_leg_is_the_declared_leg`
(`crates/topo/tests/corner_table.rs:130`) says that the union "WITHOUT
declarations glues its flush contacts on their decided zero and returns
the declared union's body, bit for bit". Both sides are the same
expression over the same operands: `declared` (`:136`) and `undeclared`
(`:138`) are each `union(&a, &b, Tol::witness())`. Their equality says
that the op is deterministic, and nothing about a declaration.

The boolean doors take no declaration (`union`, `intersect`, `subtract`,
`boolean_op_with` and `boolean_placed` in
`crates/topo/src/boolean/ops.rs`), so there is no declared arm to call.
The module header (`:1-10`), the doc comments of
`corner_aligned_leg_union_tier2_exact` and
`corner_aligned_table_four_legs_builds`, and three `expect` strings
still say "declared" of unions that declare nothing.

Found by reading; nothing was run.

## What a unit here owes

Delete the row, or keep it under a name that says determinism. The
volume rows beside it already hold that the flush contacts glue. Reword
the header, the two doc comments and the `expect` strings to say that a
flush pair glues on its decided zero.
