---
id: moved-sym-interval-door-bodies-walk-wider-boxes-than-they-lift-since-7659
kind: issue
title: Since PR 7659 three faces of the moved Sym<Interval> door bodies walk a wider parameter box than they lift, so walked and lifted differ bitwise at every ε
status: open
opened: 2026-12-03
priority: P1
cost: E
---

Moved here from GREEN's main-red row
(`main-red-walked-and-lifted-differ-on-three-moved-sym-interval-faces`,
closed by PR 8085). GERM U4c (PR 7818) found it on main `be9133f7cf`.

## Measured

`sweep`'s `volume_premises_door_bodies::walked_and_lifted_agree_bitwise_on_door_built_bodies_and_moved_copies`
(`crates/sweep/tests/volume_premises_door_bodies.rs`, slow set) fails at
the default ε, 1e-6 and 1e-12 (probe run 47049820759, main
`d21a7a0eb7`) with `walked and lifted differ where both read`, left
`3`, right `0`. Every `Interval` body, as built and as moved, and every
`Sym<Interval>` body as built, is bit-equal. Three faces of the moved
`Sym<Interval>` copies differ, each walked box wider than its lifted
one: ruled cylinder `3v1`, tube `3v1` and tube `5v1` (the boxes are in
the GREEN row).

## Cause: bisected

Bisected on hosted CI at 1e-6 (GREEN U27, run 47058667982,
`--first-parent` from the 12-01 nightly's `05056a4a5b` to
`be9133f7cf`). The first bad merge is `ca6b6414cf`, **PR 7659
(`onehome/anchor-at-a-point`)**, which reads a wall's face anchor at a
point. The merge before it, `4096468a92`, passes.

The row states an invariant: walked and lifted agree bitwise wherever
both read. So this is a regression, not a pin to re-take.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at every ε on
that assertion.

## Owed

Restore the invariant for a moved `Sym<Interval>` body (the walk and the
lift reading the anchor alike), or revise the row's claim with a ruling
from its owner. Then lift the pin.
