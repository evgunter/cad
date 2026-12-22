---
id: an-unpinned-build-of-record-tells-the-reader-to-use-a-rust-name
kind: issue
title: An unpinned build of record tells the reader to use a Rust name
status: open
opened: 2026-12-22
---


`BindingViolation`'s `Unpinned { refusal: None }` arm
(`crates/editor-core/src/stackup.rs:355`) says "evaluate it with
`EvalOptions::pin`". That is a Rust name, and the sentence also reaches
readers who hold no Rust (Python's `str()` of the refusal). It is the one
string literal a grep for `Recourse` and `…Config::` / `…Options::` finds
in `crates/*/src`; a name spliced in through a format argument would not
be found that way.

The fix says what to do in the reader's words, such as evaluating the
document with its content pin recorded.
