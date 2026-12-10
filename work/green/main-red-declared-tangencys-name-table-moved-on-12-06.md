---
id: main-red-declared-tangencys-name-table-moved-on-12-06
kind: issue
title: declared_tangency's corpus name table moved on main on 12-06, pinned unjudged
status: open
opened: 2026-12-10
priority: P2
cost: M
refs: [8879, main-red-the-corpus-readers-left-red-by-path-sweeps]
---

`lib_g16_corpus_name_digests.rs` `every_corpus_documents_name_tables_are_golden`: `declared_tangency`'s name-table digest moved from `0xca14cb18cffacb24` (pinned since `f6be2f4fde`, 2026-11-23) to `0x47cfe27b225771d8`. No other document's table moved. It is red with or without `path_sweeps` (probes 48501933796 and 48501957620). `9889174790` (2026-12-06) re-pinned this table for path_sweeps and left declared_tangency at the old value, and the nightly at `059359cd12` (2026-12-07) reads the new one. So the move is in first-parent `9889174790..059359cd12`, about sixty merges on 2026-12-06, not bisected. `revalue_corpus::revalue_declared_tangency` is red in the same window and may share the cause (SYM's `a-sym-posed-reading-carries-a-value-its-node-does-not-compute` holds the revalue rows).

PR 8879 pins the new digest unjudged and cites this row. Bisect, name the merge, and hand the judgement to its owner. Reproduce with `cargo nextest run -p editor-core --ignore-default-filter -E 'test(=lib_g16_corpus_name_digests::every_corpus_documents_name_tables_are_golden)'`.

Filed by the GREEN path-sweeps lane.
