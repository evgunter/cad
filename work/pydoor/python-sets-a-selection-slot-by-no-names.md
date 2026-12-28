---
id: python-sets-a-selection-slot-by-no-names
kind: issue
title: Python's DocEdit.set_param takes no names at a blend's selection, a shell's open faces or a draft's walls, which their constructors take
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`Node.fillet(target, radius, selection)`, `Node.chamfer`, `Node.shell(target,
thickness, open)` and `Node.draft(target, walls, ...)` each take a list of
names, read in the body they are given. At those slots `DocEdit.set_param`
(`SlotValueArg`, `crates/pncad-py/src/py/doc.rs`) takes a `NodeId`, a `Var` and
the other reads, and raises `TypeError` for names. So which edges a fillet
rounds is changed from Python only by deleting it and inserting another, which
strands what read it.

The kernel writes such a read already (`Operand::Select`, by
`DocEdit::SetParam`). Python lacks a value that says it: names alone name no
body, so it is a body and its names, or names read in the body that the slot
reads now. Found by the review of PR 11540, at `selection` and `open`; `walls`
is by reading.
