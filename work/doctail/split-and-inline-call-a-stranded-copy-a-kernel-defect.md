---
id: split-and-inline-call-a-stranded-copy-a-kernel-defect
kind: issue
title: split and inline refuse a copy whose source is gone as a kernel defect
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

A document may hold a copy whose source reads a body that has since been
deleted: the document's own delete strands it (VARIABLES VR7), and the
document loads. Splitting that copy out, or inlining a part that holds
one, refuses with

> split: a part-side edit refused: Place 2db6cf9a9961's source reads
> #18:608252c10d916cfe, which is not a variable of this document. There is
> no way through: this is a kernel defect; report it

It is the document's own state and not a kernel defect; there is a way
through (re-point the copy, or delete it); and the body is said by its
raw variable id. The same is refused where the source itself was deleted.

The carry finds it as a `RemapMiss::Read` and both verbs map that to a
refusal of their own edit (`crates/editor-core/src/refactor.rs`, `split`
and `inline`, the `RemapMiss` arms), which `ReplayTail` says as a defect.

Found sweeping for
[a placement over a source whose body is gone](../ux/a-placement-over-a-named-source-whose-body-is-gone-panics.md)
by running both verbs over a stranded copy.
Nothing panics.

## Fix

Refuse it as the verb's own refusal of a stranded reader, naming the copy
and the recourse, before the carry starts.
