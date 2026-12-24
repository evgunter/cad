---
id: a-list-holding-a-deleted-body-refuses-edits-of-its-other-members
kind: issue
title: A list with a member whose body was deleted refuses edits to its other members, and deletes of them
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

A list operand (a union's or an assemble's members, a subtraction's
tools) can hold a read of a body that was deleted: the document's own
delete strands its readers (VARIABLES VR7), and the document loads.
`DocEdit::SetMembers` then states the whole list, and the door asks every
member whether its read is live. So an edit of the list that leaves that
member alone is refused over it: adding a member, or dropping another.

Deleting another member is refused with it, since the delete by
continuation (`crates/editor-core/src/continuation.rs`, `splice`) hands
the list on by `SetMembers`. Re-pointing another member (`SetParam`) and
dropping the dead one are accepted.

Run on a union and a subtraction of three copies, the first copy deleted
by `DocEdit::DeleteNode`. Adding a fourth member:

> Union 80da58a449ff's member 1 reads #43:a6ddc4a028c1d193, which is not a
> variable of this document. Recourse: read an output of a node the
> document holds, by its node or its port

and the same of the subtraction's tool 1. Then deleting the third copy, by
continuation, refused at the world's assemble, whose list held the deleted
copy as well.

Only an API caller, or a file one wrote, comes to it. The app deletes a
node by `splice`, which takes it out of every list that reads it, and has
no control that deletes a variable; found by reading every site in the
viewer that writes `DeleteNode` or `DeleteVar`.

A member that reads the body through a named source whose body was
deleted is accepted by the same edits, which a test holds
(`crates/editor-core/tests/named_source.rs`,
`a_list_holding_a_source_whose_body_is_gone_is_edited_elsewhere`).

## Fix

`SetMembers` keeps a read that the list already holds, and asks only of a
read it brings whether it is live.
