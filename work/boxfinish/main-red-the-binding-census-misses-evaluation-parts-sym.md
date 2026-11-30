---
id: main-red-the-binding-census-misses-evaluation-parts-sym
kind: issue
title: main red: pncad-py's binding census misses Evaluation::parts_sym
status: open
opened: 2026-11-30
priority: P1
cost: E
---



## What

`crates/editor-core/src/eval/mod.rs` `Evaluation` gained `pub parts_sym`
(merged through `boxfinish/session-state`, commit `7c298f6b3d`), and
`crates/pncad-py/tests/test_binding_census.py`
`TestBindingCensus::test_every_member_of_a_matched_type_is_spelled_or_listed`
fails on it: `['Evaluation::parts_sym'] != []`. Measured on main
`5c8dcc4210` merged into `quad/widest-first` (the census's other rows
pass there). The PR gate runs the python job only on a diff touching
`pncad-py`, so main's own gate did not see it.

Owed: spell it in Python, or list it in the census's `Evaluation::` map
with why it has no Python seat.

Signed: (QUAD lane, `quad/widest-first`)
