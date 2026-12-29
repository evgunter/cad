---
id: main-red-kitchen-sinks-split-digest-moved-by-2026-12-29
kind: issue
title: Main red (slow set): kitchen_sink's split digest is off its pin since between 12-26 and 12-29
status: open
opened: 2026-12-29
priority: P1
cost: E
---

Found by BORDERS on PR 11467's branch, and the same on main at `8f0bdbcf03`,
at the default ε. `the_split_documents_evaluate_to_their_committed_digests`
(`crates/editor-core/tests/seat8_split_lowering.rs:174`, slow set) reads

`kitchen_sink: 0xcdb02ba7e0eb7b7d (want 0x5e9b4e1d75188b98)`

The other documents of the row hold. **Range:** it held on PR 11467's branch at
`1cdee2a26d`, whose last merge of main is of about 12-26. Not bisected, and
nobody has read what moved. `seat7_sweep_lowering.rs` pins the same document
and was not run.

**Owed:** say what changed in the body or the names, whether it is right, then
re-cut the constant. The method is on
`work/ux/main-red-kitchen-sinks-seat-digest-moved-again-on-2026-12-24.md`
(write both feeds out and compare them).

**`seat7`'s row too** (PERF, 2026-12-29). `the_sweep_documents_evaluate_to_their_committed_digests`
(`crates/editor-core/tests/seat7_sweep_lowering.rs`, slow set) is red on main at
`1e0d0553fc`, default ε, for `kitchen_sink` alone, with the same two values as
above. It is red in the nightly of 2026-12-29 as well (run 52457101177, main at
`ea04d42367`). PR 11250's branch reads the same value.
