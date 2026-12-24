---
id: f64-bit-compares-of-stored-geometry-await-a-retirement-disposition
kind: issue
title: step-import's bitwise_twin decides that two carriers are one from their bits, outside the consumer gate, with no disposition
status: open
opened: 2026-10-02
priority: P3
cost: E
---

## What

TQUERY's rim repair swept production code for `to_bits()` reads of
`Bounds::lo()`/`hi()` that decide coincidence (the `rim_of` shape Ev
ruled a retired coincidence check on PR 3156). That pattern cannot
see a bit compare of plain `f64` stored values, so a second pass
looked at every production `to_bits()` outside `#[cfg(test)]`
modules. Two compare stored geometry and decide identity from the
bits; whether each is a coincidence check under `docs/DESIGN.md`'s
retirement ("Production bit-identity coincidence checking is
RETIRED") has not been decided:

- `crates/mesh/src/planar.rs` `same_position` — a point is the far
  point when its three coordinates are bit-equal (its doc argues the
  signed-zero case).
- `crates/step-import/src/on_built.rs` `bitwise_twin` — a parsed
  NURBS carrier IS a wall's boundary iso-curve when degree, knots,
  control points and weights are bit-equal (the iso rung,
  `build::column_match`).

`scripts/gates/bit-identity-consumer.sh` sees neither (it matches
`bit_identity::|repr_bits|eq_bits`), and
`work/ciw/the-bit-identity-consumer-gate-cannot-see-a-to-bits-read-of-bounds.md`
widens it to `Bounds` accessors only.

## Not these

The rest of the second pass is hashing and memo keys
(`mesh/src/memo.rs`, `bvh/src/aabb.rs`, `geom-core/src/bit_identity.rs`,
`Interval::repr_bits`), exactness tests of a single value against a
constant (`step-import` weights `== 1.0`), STEP parse-record dedupe of
unit factors (`step-import/src/entities.rs`), diagnostics that report
ulps (`profile/src/lift.rs`), and test-only code: `topo/src/fixtures.rs`
and `topo/src/seqgen.rs` (`chord_of` bit-compares a member's start and
end, but `seqgen` is `#[cfg(test)] pub(crate) mod seqgen;` in
`crates/topo/src/lib.rs`).

**The pass's blind spot, and its re-check.** It skipped `#[cfg(test)]`
blocks inside a file, not a `#[cfg(test)]` on the parent `mod` line, so
`seqgen` first read as production. Every hit above was re-checked
against its crate's `mod` line: `mesh` declares `mod planar;` and
`step-import` declares `mod adopt;` with no `cfg`, so those two are
production. The ~45 hits in `editor-core`, `viewer`,
`pncad-py` and `demos/tour` were classed by file (document values,
quantity formatting, memo keys) and not read one by one — the open
gap of this sweep.

## The shape to give

Per site: a disposition — not a coincidence check (say why in its
doc), or routed through `bit_identity::eq_bits`, allowlisted with a
retirement-scheduled note, or replaced by a structural or recorded
fact as `rim_of` was.

Moved from `work/issues/` to `work/blind/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

Moved from BLIND to CIW on 2026-11-20, by `git mv`, when BLIND merged into CIW: BLIND held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CIW carries.

## One site left (2026-12-24, tracker clean-up)

`same_position` is gone from `crates/mesh/src/planar.rs`. What waits for a
disposition is `bitwise_twin` (`crates/step-import/src/on_built.rs`).
