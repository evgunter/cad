---
id: three-sets-of-a-small-enum-are-each-their-own-bitset
kind: issue
title: CurveKindSet, SurfaceKindSet and LeanSet are three copies of one bitset, two of which print bits
status: closed
closed: 2026-12-26
pr: 11357
opened: 2026-12-24
priority: P3
cost: E
---

`CurveKindSet` and `SurfaceKindSet` (`crates/topo/src/query.rs`) and
`LeanSet` (`crates/editor-core/src/names/geompred.rs`) each hold a `u8`
with a bit per variant of a closed enum, and each write out `of`, `just`,
`contains`, `is_empty`, `iter` and the bit of a variant.

They have drifted already. The two kind sets assert that their enum fits
the `u8`, and `LeanSet` does not. `LeanSet` prints its members, and the
two kind sets derive `Debug`, so a `GeomPred.surface_kind` in Python
prints as `SurfaceKind(SurfaceKindSet(1))`.

## Owed

One generic set of an enum with an `ALL` roster, which the three name, and
whose `Debug` prints the members.

## Read 2026-12-26 (nothing run)

Still three copies. One detail above no longer holds: `SurfaceKindSet`
(`crates/topo/src/query.rs`) holds a `u16`, while `CurveKindSet` and
`LeanSet` hold a `u8`. So the generic set needs a word wide enough for the
largest roster, or a width by enum. `LeanSet` also has two readers of its own beside the shared
methods, `holds` and `turns_on` (`crates/editor-core/src/names/geompred.rs`),
which read `Lean::ways`: they are not part of the shared set, and as
inherent methods they would need a wrapper or free functions in
`editor-core` if the generic type lives in another crate.

## Closed

Built (PR 11357), since the set of an edge's turns would have been a
fourth. `topo::query::SetOf` is the one set of a `Listed` enum: it asserts
that the enum fits its bits, and it prints its members. `CurveKindSet`,
`SurfaceKindSet`, `EdgeTurnSet` and `LeanSet` are names for it. It is a `u16`
for all four, and `holds` and `turns_on` are free functions.
