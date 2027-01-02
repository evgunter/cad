---
id: a-long-operation-reports-no-progress-and-cannot-be-cancelled
kind: issue
title: A long operation reports no progress and cannot be cancelled until it ends
status: open
opened: 2026-12-23
priority: P1
cost: X
points: 20
refs: [a-clearance-sweep-is-not-cancellable-inside-its-node, a-unions-fold-of-a-family-grows-faster-than-its-members]
---

## What

Disclosed at `docs/DESIGN.md:2186` and
`crates/viewer/GUI-DESIGN.md:160`. A `CancelToken`
(`crates/editor-core/src/eval/mod.rs:3944`) is read between nodes,
levels and family members, so one slow boolean or fit holds its worker
to the end, and the viewer can show only which feature that is, beside a
count that stands still (`a-run-says-how-far-it-has-come-between-its-nodes`).

Two cases have rows of their own:
`a-clearance-sweep-is-not-cancellable-inside-its-node` and
`a-unions-fold-of-a-family-grows-faster-than-its-members`.

The run between nodes is cancellable already. P1 since 2026-12-28 (from P2):
`docs/DESIGN.md` `[failure]` says that how long a run may take is its caller's to say by
stopping it, and that no limit on the total refuses anything (Ev, PR 11000). So this is the
one bound on a long operation, and it holds between nodes only.

Not to be threaded through the kernel on its own: what
`work/scalar/work-is-counted-in-one-unit-where-it-is-done.md` hands down has room for the stop,
and a spent cap and a stop leave an operation by the same way.

## Done when

The kernel's long loops read the token and report how far they are, and
the viewer shows it and offers a cancel.
