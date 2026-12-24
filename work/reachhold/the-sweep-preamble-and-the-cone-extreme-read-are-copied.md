---
id: the-sweep-preamble-and-the-cone-extreme-read-are-copied
kind: issue
title: The gate → clone → sweep_and_settle preamble is written three times in boolean/mod.rs
status: open
opened: 2026-10-06
priority: P4
cost: E
refs: [4135]
---


Left by the last fix pass of PR 4135, from its first review. Trimmed
2026-12-24 to what remains: the row's other half, `conic_clearance`'s copy
of `first_harmonic_arm`'s extreme read, went when both were removed.

`sweep_traces_with_pad`, `sweep_split` and `sweep_records`
(`crates/topo/src/boolean/mod.rs`, all behind `sweep-testing`) each write
the same preamble: gate the operands, clone them, `sweep_and_settle`.

The fix owed: one preamble the three share.
