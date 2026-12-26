---
id: splitting-a-stranded-revolve-says-kernel-defect
kind: issue
title: editor-core: splitting a stranded revolve says a kernel defect
status: open
priority: P3
cost: M
opened: 2026-12-24
---

A revolve whose line runs along a piece that an edit dropped is
unresolved, which is a state that a person's own edit reaches. A split of
it into a part refuses with "this is a kernel defect; report it", so the
person is told to report their own document. A revolve whose profile was
deleted says the same, so this is not new to the line.

What it should say is the stranded read, and what to do about it, in the
words that the evaluation refuses with (`NodeErrorKind::AxisPiece`,
`NodeErrorKind::UnresolvedRead`). The refusal is `editor_core::split`'s
(`crates/editor-core/src/refactor.rs`).

## Read 2026-12-26 (nothing run)

Where the words come from: the carry of the cut's nodes into the part maps a
read it has no copy of (`RemapMiss::Read`) to `SplitError::PartEdit` over
`EditError::OperandUnresolved`, and a part-side insert that refuses is
wrapped by `part_refused` the same way. `ReplayTail` then ends every
`OperandUnresolved`, `UnresolvedInput` and `AxisLine` on
`geom_core::KERNEL_DEFECT_ENDING`. Its comment gives the ground: each edit
re-writes what the document already holds, validated when it was written. A
read that a later edit stranded is the case that this leaves out. Which of
the arms the stranded line takes was not traced.

`SplitError` already has the pattern for such a state: `UnresolvedVarCrossesCut`,
`NameOnDroppedStep` and `LoftOnDroppedStep` each refuse as the person's own
document state, the last from a `RemapMiss` in that same closure. So the likely step is an
arm of that kind made in the closure's `Read` case. `ReplayTail` serves
`Replay::Inline` as well, so inlining a part that holds such a revolve may
say the same; not traced.
