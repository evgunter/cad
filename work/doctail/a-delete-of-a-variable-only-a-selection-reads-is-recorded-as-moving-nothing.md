---
id: a-delete-of-a-variable-only-a-selection-reads-is-recorded-as-moving-nothing
kind: issue
title: the walks over definitions leave out a selection's reads, so deleting a variable that only a selection reads is recorded as not structural
status: open
opened: 2026-12-23
priority: P3
cost: E
---

`Doc::definition_edges` (`crates/editor-core/src/doc.rs:1540`) lists what each
definition reads, and leaves out the reads of a selection
(`VarDef::Select`) and of a pick (`VarDef::Pick`). It serves the order of
evaluation, and also `Doc::reached_through_definitions`
(`crates/editor-core/src/doc.rs:1491`), which `Doc::var_readers`
(`crates/editor-core/src/doc.rs:1466`) asks for the nodes that read a variable.

So a node that reads a variable only through a selection's index is not
among that variable's readers, and `DocEdit::DeleteVar` records
`structural: !doc.var_readers(id).is_empty()`
(`crates/editor-core/src/edit.rs:10599`), which is then false for a
deletion that does move what is evaluated.

Read in the code and not run: the review of PR 10254 found it beside its
rows, and that PR's sweep of unread variables counts readers by
`Doc::read_sites`, which lists a selection's reads. Start by showing it
with a variable read only by a selection's index.

## Fix

`var_readers` follows a selection's reads and a pick's. If they cannot
join `definition_edges`, which also orders evaluation, it follows them
apart.
