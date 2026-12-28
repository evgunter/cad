---
id: bar-minus-block-naming-row-passes-without-a-result
kind: issue
title: subtract_block_from_bar_never_fails_in_naming passes on any failure outside naming
status: open
opened: 2026-12-25
priority: P3
cost: E
---

`crates/editor-core/tests/m4_pr3_names_rework.rs:114`,
`subtract_block_from_bar_never_fails_in_naming`, cuts a bar
`[1, 2] × [−1, 4] × [0, 0.5]` by the plate `[0, 3]² × [−0.25, 0.75]`, which
leaves two stubs. Its one assertion is inside `if ev.value(s).is_none()`,
and says only that the error's class is not `Naming`.

So the row passes, and names nothing, if:

- the boolean refuses for any reason, since the emitter then never runs;
- an operand fails and the subtract is poisoned, since `node_error`
  (`crates/editor-core/src/eval/mod.rs:733`) answers the operand's error.

It also does not read the name table when a value does stand.

Its comment allows "a typed BOOLEAN refusal (body cardinality)" for a
result of two bodies. That allowance looks stale: the kernel builds
results of two solids (`crates/topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs:16`,
wall to wall), and no refusal spelled `cardinality` is left in
`crates/topo/src`.

**The fix**: assert that the value stands and that `ev.table_at(s)` is not
empty, as `union_cross_bar_names_totally` in the same file does, and drop
the allowance.

**Not verified**: found by reading. The row was not run, so whether the
subtract stands today is inferred from the results above. If it refuses,
assert the refusal it gives.
