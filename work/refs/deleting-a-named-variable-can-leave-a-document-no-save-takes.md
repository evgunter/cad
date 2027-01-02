---
id: deleting-a-named-variable-can-leave-a-document-no-save-takes
kind: issue
title: Deleting an index that something reads lands, and can leave a document that the save then refuses
status: open
opened: 2026-12-23
priority: P2
cost: M
rides_with: a-rank-change-leaves-readers-unsaveable
---

`DocEdit::DeleteVar` takes a named variable out whatever reads it
(`crates/editor-core/src/edit.rs:10577`): the readers stay, unresolved, and are
to refuse at evaluation. But some readers are ones the persist check asks
about, so the document the door hands out is one that `save` refuses.

Seen in the random-edit row of PR 10254's review
(`crates/editor-core/tests/review_10254_unread.rs`), which counts the refusals of a save
after each landed edit. Over its seeds, 87 deletions landed, and after 44
of them the document would not save:

- 29 times `SnapshotError::SelectionShape`, the variable being one that a
  selection reads;
- 8 times `SnapshotError::IndexSeat`, the variable seating an index;
- 7 times `SnapshotError::SlotVarKind`, the variable filling a node's slot.

The door and the checks are the same on main without that PR
(`crates/editor-core/src/persist/check.rs`, `SnapshotError::IndexSeat` and its
neighbours), so its sweep of unread variables is not the cause.

The viewer has the op too (`SessionOp::DeleteVar`,
`crates/viewer/src/session.rs:3179`), which commits the same edit. Whether a
person then meets the refusal at Save was not tried.

## Fix

Either the door refuses a variable whose loss the check would refuse,
naming the reader, or the check admits an unresolved read there as it does
in an expression. Which of the two is a question of what a deleted
variable's readers are meant to be.

## Corrected (REFS, 2026-12-26)

**Only a deleted index does this.** A designer ran the random-edit row
again on main at `c10d6c7bd0` and looked at each document that would not
save: all 37 were deletions of an index. 23 failed as `IndexRank`, 8 as
`IndexSeat` (`AfterNoIndex`) and 6 as `SlotVarKind`, at a union's or an
assemble's member. An ordinary variable's deletion saves, as VARIABLES
VR7 says. None of the 37 panicked at evaluation. So this is the case of
[a rank change](a-rank-change-leaves-readers-unsaveable.md), and has its
answer.
