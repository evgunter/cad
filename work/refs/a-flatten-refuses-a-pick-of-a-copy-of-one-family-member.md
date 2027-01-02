---
id: a-flatten-refuses-a-pick-of-a-copy-of-one-family-member
kind: issue
title: flatten refuses a copy of one member of a family where a pick reaches into the copy, since no pick reads one member
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`xs` is a family of `⊔`s, or of copies of them, and `C = place(xs[1])` is the
identity copy that `flatten` takes away. A read of a piece of `C`, a named or an
unnamed pick, would have to read that piece of `xs[1]`. `flatten` refuses it
before it edits anything (`FlattenError::PickOfMember`,
`crates/editor-core/src/refactor.rs`). Before PR 11500 it wrote the pick over
the whole family, in silence, and what read it no longer evaluated.

Two things are in the way:

- `MovedReads::definition` (`crates/editor-core/src/refactor/moved_reads.rs`)
  writes what a pick reaches as a plain body, and drops the index.
- `pick_of` (`crates/editor-core/src/eval/wire.rs`) reads the placement's whole
  value, and takes no index under a pick, so for a family of copies of `⊔`s
  there is no pick to write.

**Wanted:** a pick may reach into one member of a family, `xs[1].b`, and
`flatten` writes the picks of `C` so. The scene is the test
`a_pick_of_a_copy_of_one_member_of_a_family_refuses`
(`crates/editor-core/tests/a_refactor_carries_every_pick.rs`).
