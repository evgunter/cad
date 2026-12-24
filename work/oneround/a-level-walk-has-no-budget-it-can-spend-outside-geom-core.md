---
id: a-level-walk-has-no-budget-it-can-spend-outside-geom-core
kind: issue
title: A walk read a level at a time has no budget it can spend outside geom-core, so carrier_distance's walk of a run's pieces goes through the depth-first core
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

Found by the ONEROUND delta review of PR 9825 (`review/PR-9825/delta-2.md`,
s2). `carrier_distance::walk_pieces`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`) reads a run's
pieces a level at a time on one `geom_core::bisect::Budget`. It can only
spend that budget through `bisect_within`, the depth-first core: its
field is private and it has no spend of its own
(`crates/geom-core/src/bisect.rs:68`). So the walk calls `bisect_within`
once per level, never halves through it, checks `Budget::left` itself
before each level, and holds an `unreachable!` for the core's
`Exhausted`. `geom_core::bisect`'s header still says pieces are "read
depth first".

A spend on `Budget` (or a level walk in the core beside `bisect_within`)
would let the walk be a plain loop over levels, with no `unreachable!`.
That is a change to `geom-core`, so PR 9825 leaves it.
