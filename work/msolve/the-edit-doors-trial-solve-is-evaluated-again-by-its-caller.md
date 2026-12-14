---
id: the-edit-doors-trial-solve-is-evaluated-again-by-its-caller
kind: issue
title: The edit door's trial solve evaluates the gesture's document, and its caller evaluates the accepted document again
status: open
opened: 2026-12-09
priority: P4
cost: M
---

Split out of `test-callers-solve-beside-their-own-evaluation` on review of PR 8796 (the msolve6 sweep): this is new API, a design question that the mechanical test sweep cannot close.

`crates/editor-core/src/edit.rs`, `rebundle_by_geometry`: solves
`tried.doc` (the gesture applied) for its `fault(placement)`, and in
the branch where `take(raw, tried)` keeps that document the caller's
next evaluation of the accepted document evaluates it again. The
door holds no evaluation of `tried.doc` to read from and returns
none, so sharing it is new API on `Recorded`.
