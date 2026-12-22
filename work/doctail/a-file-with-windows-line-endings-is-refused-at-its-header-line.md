---
id: a-file-with-windows-line-endings-is-refused-at-its-header-line
kind: issue
title: a .pncad whose line endings became Windows ones is refused at its id line
status: open
opened: 2026-12-22
priority: P3
cost: E
---


## Finding

A `.pncad` file whose line endings were rewritten to CRLF does not load.
`parse_id_line` (`crates/editor-core/src/persist/mod.rs:711`) splits at
`\n` and hands what is left, with its `\r`, to `DocumentId::parse_hex`,
which refuses it, so the file fails with `PersistError::HeaderId` and
the advice to regenerate it. The JSON body does not mind the endings.

Nothing in the viewer writes such a file. It arises from a git checkout
with `autocrlf`, or from text copied out of the browser build with **Copy
document** and pasted into an editor that saves Windows line endings.
Found while testing that round trip: the document is whole, one
character per line is different, and the message reads as damage.

## The question

The header's doc says it is strict on purpose: "any other spelling is a
tampered or foreign file". Either accept a trailing `\r` on that line, or
keep refusing and say what is wrong (the line endings changed). Accepting
it costs nothing on the write side, which emits `\n` only.
