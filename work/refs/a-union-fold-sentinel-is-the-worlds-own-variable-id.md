---
id: a-union-fold-sentinel-is-the-worlds-own-variable-id
kind: issue
title: FOLD_A, the union fold's private read, is the same variable id as the world's space
status: open
opened: 2026-12-25
priority: P4
cost: C
---

Found by reading. A latent hazard: no path was found on which the two
meet today, and nothing keeps them apart.

A union's fold keys the two sides of each step by private reads,
`FOLD_A = VarId::new(0, 0)` and `FOLD_B = VarId::new(0, 1)`
(`crates/editor-core/src/names/role.rs:1270`, `:1273`). The world's space
is `VarId::WORLD = VarId::new(0, 0)` (`crates/editor-core/src/var.rs:33`).
So `FOLD_A == VarId::WORLD`, a variable that every document holds
(`Doc::empty` puts it in `vars`). `is_fold_side`'s doc says that a fold
side is told apart from "a read a document holds", which is false of this
one. `FOLD_A`'s own claim, that no document *mints* it, is true.

## Why they do not meet today

- A `From` read is an input that holds a body, and the world's variable
  holds a space, which is refused at a body seat. A placement into the
  world adds no name segment. So no emitter writes `From` over the world.
- The collapse (`names/emit_union.rs`, `orient`, `held_collapses`)
  descends only the chain of fold sides at a name's head, and stops at the
  first member read.
- A name in a file that carries either sentinel is refused at load.
  `persist/check.rs:2614` asks `mint.has_var`, which knows nothing of the
  world, and not `Doc::has_minted_var`, which answers `true` for the
  world and so for `FOLD_A`.

## What would make them meet

- That load check spelled with `Doc::has_minted_var`, the public door and
  the one its neighbours at `:1005` and `:1092` call: a file that names
  `FOLD_A` would load, and one that names `FOLD_B` would not.
- A fold-headed name that reaches `refactor::carry`, whose read map sends
  `VarId::WORLD` to the target's space (`src/refactor.rs:466`): `FOLD_A`
  would be rewritten to that space's variable, where any other unmapped
  read is a miss.
- A name segment that carries a space as its read.

Tests also use `VarId::new(0, 0)` as "a variable no document has", for
example `doc.var_named(name).unwrap_or(VarId::new(0, 0))` in
`tests/m10_4_stackup_interval.rs:96`. That is the world, which every
document has.

## Owed

Give the sentinels digests that `VarId::WORLD` does not have, keeping
`FOLD_A < FOLD_B` (the fold's names are ordered by read before they are
collapsed), and a `const` assertion that neither equals `WORLD`. The
literal `VarId::new(0, 1)` is spelled in tests as an unminted read, so
grep for it when choosing.
