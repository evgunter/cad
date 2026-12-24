---
id: an-actions-minted-ids-are-a-vec-parallel-to-its-edits
kind: issue
title: An action's record keeps what each edit minted in a Vec parallel to its edits, Some exactly where the edit is an insert
status: open
opened: 2026-12-06
priority: P4
cost: E
---


Found by BOXFINISH's constructed-loop sweep (two parallel collections
indexed alike where an entry of one must match the arm of the same
entry of the other); the class was fixed there for `profile`'s
constructed loop, whose directions now live in each segment's arm.

`editor-core::edit::Recorded` (and the `Recording` that builds it)
holds `edits: Vec<DocEdit<P>>` and `minted: Vec<Option<RecipeNodeId>>`,
"what each edit minted, in the order the edits applied". Entry `k` of
`minted` is `Some` exactly where `edits[k]` is an `InsertNode`
(`EditRecord::minted`: "The id an `InsertNode` minted, `None`
otherwise"). One place keeps them in step (`Recording::take` pushes
both), and both fields of `Recorded` are public, so a `Recorded` can be
written whose `minted[k]` names a node beside a `SetParam`, or one
`minted` entry short. A record that kept each applied edit with what it
minted (one `Vec` of pairs, or the id inside the insert's own record)
would make both unwritable.

Not fixed on the finding branch: outside its fence (the document
layer's edit record, doctail's ground). Its readers were not
surveyed.
