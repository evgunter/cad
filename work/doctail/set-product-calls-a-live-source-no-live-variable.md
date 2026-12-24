---
id: set-product-calls-a-live-source-no-live-variable
kind: issue
title: SetProduct over a source whose body was deleted says the source names no live variable
status: closed
closed: 2026-12-24
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

`DocEdit::SetProduct` over a named source whose body was deleted refuses
with "#56:afd489… is no product: it names no live variable". The source is
live and has a name; it is the body it reads that is gone. The document's
insert says the same state by the source's name, "bracket, a source whose
body is no longer in this document" (`EditError::SourceBodyGone`).

`product_read` (`crates/editor-core/src/edit.rs`) refuses a read that
resolves to nothing and one whose body is gone by the same
`ProductReadFault::Unresolved`.

Found by the review of PR 10194.

## Fix

A fault of its own for a live source whose body is gone, with the insert's
words. It is a wire tag in `pncad-py` too, which is why it did not ride
with that PR.

## Closed

`ProductReadFault::SourceBodyGone` says that the source's body is gone,
apart from a source that names no live variable.
