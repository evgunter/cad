---
id: a-mate-on-an-unmarked-face-is-refused-as-a-node-that-is-not-live
kind: issue
title: a mate written on a part's face without the instance's mark is refused as naming a node that is not live
status: open
opened: 2026-12-29
priority: P3
---

Found by a review of PR 11250, from Python. An instance marks every name of
its copy, so a mate's side at one names a face as `OfPart` over the part's own
name. One written with the part's name alone is refused by the edit door with
"refers to a node that is not live". That is true of the id, and does not say
what is missing.

Where a name is evaluated, the refusal says that the mark is left out and offers
the marked name (`crates/editor-core/src/names/placed.rs`, `left_out`). That
asks the body's name table. The edit doors read the document alone
(`crates/editor-core/src/edit.rs`, `apply`), so the same question is not one
call there.

**Wanted:** the door says that a face read at an instance has to have its mark,
wherever the side is read at a body whose names come from one, and says how the
name is written.
