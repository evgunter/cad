---
id: main-red-the-gather-under-a-union-certifies-in-two-leaves-where-its-row-pins-four
kind: issue
title: main red: the gather under a union certifies in two leaves with the read door shut, where its row pins four
status: open
opened: 2026-12-27
priority: P2
cost: C
---

`a_gather_records_its_gate_once_at_every_taker::the_gather_under_a_union_driven_certifies_its_leaves`
(`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs`, slow set, eps 1e-9)
fails at the pose with the read door shut over ±0.1 rad: every leaf certifies and none is refused, in
2 leaves where the row pins 4.

- **Seen** on main alone at `d5627c47558` (2026-12-26), and with the same message on the branch of
  PR 11705 with that main merged.
- **Green** on the same branch at `ba29368c8dc`, earlier the same day, before that main.
- So a merge to main on 2026-12-26 moved it. Not bisected.

The row's doc says that 2 leaves at ±0.1 is what a drive gives "where a moving value's ends are its
own number's", so the count is one the row was written to catch, and not only a better one.

**Done** when the cause is known, the 2 leaves are found sound or not, and the row pins what is right.
