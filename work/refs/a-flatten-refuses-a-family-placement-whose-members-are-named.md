---
id: a-flatten-refuses-a-family-placement-whose-members-are-named
kind: issue
title: flatten refuses a family's own placement where a name says one of its copies' entities, since nothing spells it after
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`P = {k: place(xs[k])}` is an identity placement of a family into the world. It
names its copies' entities as its own members, `Member { at: k = 1, of: … }` at
`P`. `flatten` of `P` deletes it, and what it copied names the same entity
differently, so a paint, a measure or a union's name over `P`'s goes nowhere.
`flatten` refuses where the document holds such a name
(`FlattenError::MemberNameUncarried`, `crates/editor-core/src/refactor.rs`).
Before PR 11500 it lost the name in silence.

**Wanted:** `flatten` writes each such name as the copied family says the
entity. Where the copied family is a placement too, that is its own `Member` at
the same index. Where it is a family of another verb, its members are named by
that verb, and `shape_of` there has no one answer yet.

The scene is the test `a_name_that_a_familys_placement_gives_refuses`
(`crates/editor-core/tests/a_refactor_carries_every_pick.rs`).
