---
id: a-flatten-gives-two-readers-of-a-copy-of-a-pick-one-name-key
kind: issue
title: flatten of a copy whose source is an unnamed pick re-keys the names of two lists that read the copy by the one variable written last
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by reading, in PR 11500; not run, there or on main.

A placement `C` copies an unnamed pick, at the identity, out of a new space.
Two `⊔` list `C`, and a selection of each names an entity by `From { read: C, .. }`.
`flatten` of `C` writes the pick again at each seat, so each `⊔` gets a variable
of its own. `MovedReads` (`stands_for`,
`crates/editor-core/src/refactor/moved_reads.rs:351`) keeps one variable for `C`,
the last written, and `Reread` (`crates/editor-core/src/refactor.rs:2950`) keys
every name of either `⊔` by it. If so, the first `⊔`'s selection names nothing.

**Wanted:** a test of that scene. If it fails, a name's key is looked up by the
`⊔` that the name is of, as well as by the read.
