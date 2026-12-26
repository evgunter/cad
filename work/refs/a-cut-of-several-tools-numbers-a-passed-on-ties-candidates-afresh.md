---
id: a-cut-of-several-tools-numbers-a-passed-on-ties-candidates-afresh
kind: issue
title: a cut of several tools numbers a passed-on tie's candidates afresh
status: open
opened: 2026-12-24
priority: P3
---

A tie's candidates keep the numbers that the node which minted the tie gave
them (names README, N4). A cut with one tool, a blend and a shell pass a
tied row on with its numbers (`Lineage::Carried`,
`crates/editor-core/src/names/defer.rs`). A cut with a list of tools runs
the union's fold, whose first view numbers the candidates in key order
(`member_view`), and `names::emit_union::pass_on_kept` writes the row with
those (`put_entry`).

So after such a cut, a split that separates two tied candidates can give
one half the other's number. The number is no part of a name and reaches no
digest, so no name and no selection is wrong today. Found by reading.

**What would close it**: the fold's view carries each row's numbers, as
`narrow_into` does.
