---
id: a-change-past-a-fork-in-the-folders-history-has-no-way-back
kind: issue
title: A change past a fork in the folder's history is kept on disk, and nothing in the viewer reaches it after a reopen
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---


Found by the review of PR 9887 (UX, the question asked before unsaved work
is replaced), 2026-12-23.

## What

A folder's history holds every action as it is made. After a reopen,
**Redo** goes forward only where a state has one child: `History::redo`
follows `active_child`, and `History::read_tree` leaves that unset at a
fork, so a reopened Redo does not choose a branch. Any state past a fork is
then on disk and out of reach: no pane shows the tree, and no command names
a state. Two ways to get there, both ordinary:

- **One window:** undo, then make a different edit. After a reopen neither
  branch is reached by Redo.
- **Two windows on one file, neither saving:** each edits. Both edits are
  children of the head's node, so a reopen reaches neither.

`a_fork_another_window_made_keeps_nothing`
(`crates/viewer/tests/leaving_review.rs`, on
`ux/ask-before-replacing-reviewer-tests`) shows the second.

## Why it is not PR 9887's

PR 9887 counts such a change as lost, and asks before the document goes
where the fork exists by then. It cannot ask where the fork comes after:
the first window closes with its edit the only child, unasked and rightly,
and the second window then edits. Only a way back closes that.

## The question

What the person is offered at a fork: Redo choosing one (the newest, the
one last stood on) with a way to the other, a list of the branches, or a
view of the tree. The states are all kept, so nothing in the store changes.
