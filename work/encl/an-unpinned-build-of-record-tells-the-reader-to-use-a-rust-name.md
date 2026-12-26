---
id: an-unpinned-build-of-record-tells-the-reader-to-use-a-rust-name
kind: issue
title: An unpinned build of record tells the reader to use a Rust name
status: closed
opened: 2026-12-22
priority: P4
cost: C
branch: embedsmooth/quick-smallwords
closed: 2026-12-26
pr: 11447
---


`BindingViolation`'s `Unpinned { refusal: None }` arm
(`crates/editor-core/src/stackup.rs:355`) says "evaluate it with
`EvalOptions::pin`". That is a Rust name in a
sentence a person reads. Today only Rust callers reach it (`pncad`
re-exports the sensitivity driver; the Python bindings and the viewer do
not name it), so nobody without the Rust API sees it yet. It is the one
string literal a grep for `Recourse` and `…Config::` / `…Options::` finds
in `crates/*/src`; a name spliced in through a format argument would not
be found that way.

The fix says what to do in the reader's words, such as evaluating the
document with its content pin recorded.

## Closed

The refusal now ends "evaluate the document again with its content pin
recorded".
