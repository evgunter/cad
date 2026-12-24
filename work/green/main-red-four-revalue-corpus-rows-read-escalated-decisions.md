---
id: main-red-four-revalue-corpus-rows-read-escalated-decisions
kind: issue
title: Main red: four revalue_corpus rows (boss_union, plate_param, and each apart) read 18 and 36 escalated decisions against 0
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by COINCIDE's named-edit lane (PR 9917), which touches none of this.

`revalue_corpus::revalue_boss_union`, `revalue_plate_param`
(`crates/editor-core/tests/revalue_corpus.rs:406`) and each one's
`_apart_to_its_parting` (`:518`) fail on "a decision the f64 channel
escalated": 18 for both of `boss_union`'s rows and 36 for both of
`plate_param`'s, where the rows ask for 0.

- **On main**: run on main's own crates at c80df743f1 (libraries at opt-level
  1, tests at 0, the default ε), all four with these counts.
- **On that branch** merged with main f173a0cc21: the same four, the same counts.

Not bisected, and which gate escalates is not read. They are slow-set
rows, so no PR gate runs them unless a diff edits their file.
