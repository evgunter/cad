---
id: a-long-operation-reports-no-progress-and-cannot-be-cancelled
kind: issue
title: A long operation reports no progress and cannot be cancelled until it ends
status: open
opened: 2026-12-23
priority: P2
cost: X
points: 20
refs: [a-clearance-sweep-is-not-cancellable-inside-its-node, a-unions-fold-of-a-family-grows-faster-than-its-members]
---

## What

Disclosed at `docs/DESIGN.md:2186` and
`crates/viewer/GUI-DESIGN.md:160`. A `CancelToken`
(`crates/editor-core/src/eval/mod.rs:3944`) is read between nodes,
levels and family members, so one slow boolean or fit holds its worker
to the end, and the viewer can show only that it is busy.

Two cases have rows of their own:
`a-clearance-sweep-is-not-cancellable-inside-its-node` and
`a-unions-fold-of-a-family-grows-faster-than-its-members`.

The run between nodes is cancellable already, and nobody is known to
need more yet, which is why this ranks below P1.

## Done when

The kernel's long loops read the token and report how far they are, and
the viewer shows it and offers a cancel.
