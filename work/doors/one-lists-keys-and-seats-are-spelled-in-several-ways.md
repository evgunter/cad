---
id: one-lists-keys-and-seats-are-spelled-in-several-ways
kind: issue
title: What a list leaves out is keyed, addressed and refused in several spellings that say one thing
status: open
opened: 2026-12-24
priority: P4
cost: M
---


Style findings of the review of PR 10573 that its fix pass left. None changes what a document means.

- `crates/viewer/src/lists.rs` adds keys to an entry in three ways: the free `less`, `Rewritten::leaving_out` and `Entry::leaving_out_as`. After `write_door` has called the second, an entry's `reads` and its `written` disagree.
- `SlotId::LeftOut { entry, key, k }` numbers a list by its entries, and `SlotId::Index { seat, k }` by its seats (`crates/editor-core/src/node.rs`). So `left_out_values` turns a seat back into an entry, and nearly repeats `seat_indices`.
- Index values are made a `u32` key in `checks/pieces.rs` (`key_at`), `edit.rs` (`written_key`) and `eval/wire.rs` (`family_less`).
- `InputFault` and `ListFault` are one enum twice, with a conversion each way, so each new fault is written in both.
- The two halves that a split makes of each member are spelled as `[0, 1]`, `* 2`, `/ 2` and `% 2` in `lists.rs` and `world.rs`.
- `Bodies` has ten readers of its entries (`seated`, `seated_in`, `seated_mut_in`, `entry_in`, `read_in`, `family_in`, `rows`, `rows_mut`, `reads`, `entries`), and nothing says which to reach for.
