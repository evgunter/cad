---
id: a-formula-reads-a-size-that-its-own-edit-mints
kind: issue
title: A formula reads a size that its own edit mints only by the size's name
status: open
opened: 2027-01-02
priority: P2
cost: E
---

An edit that inserts a node can mint the table, the size and the node in one
step, and the node's formula then reads the size by its name
(`screw.pitch`). It cannot read it by its place in the edit's table:
`Formula::fresh(1, …)` of a size refuses (`EditError::FreshKind`,
`crates/editor-core/src/edit.rs`) and says to read the entry as a thread's
size, which no formula does. A caller that mints a size and does not know
its name has to ask for one first.

What it wants: a length of a fresh entry as a leaf of a formula, beside
`Formula::named_size_length`, and the refusal naming it.
