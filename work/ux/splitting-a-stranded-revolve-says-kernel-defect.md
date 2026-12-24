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
