---
id: a-pattern-and-a-name-each-ask-on-their-own-whether-a-mark-is-missing
kind: issue
title: A pattern and a name each ask on their own whether only an instance's mark is missing
status: open
priority: P1
opened: 2026-12-29
---

From the second look at PR 11250. Two functions answer one question, whether
something finds nothing only because it leaves out an instance's mark:

- `names::left_out` (`crates/editor-core/src/names/placed.rs`), of a **name**.
  It takes every mark off both sides, wants one of this document's instances
  among those left out, and passes over a name whose every id this document
  minted.
- `unmarked` (`crates/editor-core/src/names/select.rs`), of a **pattern**. It
  takes the marks off a name's head one at a time, wants every name of the
  table to be an instance's, and asks no id.

So they differ. A pattern that has the outer mark and lacks one inside the part
is told so, and a name is not. A pattern over an assembly of copies answers
nothing, without a word, where a name is told. One rule, asked once with what
the reader matches by, would answer for both.

It was not done in that PR: a pattern has no ids to ask, and does not say
whether an empty answer was meant, so what it refuses has to be decided first.
