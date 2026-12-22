---
id: an-opaque-value-that-encloses-its-real-over-the-box-is-not-told-from-an-iterate
kind: issue
title: An opaque value that encloses its real over the box is not told from an iterate, so the read door declines on both
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
---

Found by the read door's unit (`boxfinish/read-door`, 2026-12-06), on
the designers' caution after its finding that an iterate is no
enclosure.

**What the door does.** `crates/geom-core/src/sym/read.rs`'s first-order
walk declines at every `SymOp::Opaque`: a margin whose expression holds
one reads its value's interval alone (the normal form still reads it
where the opaque cancels as an indeterminate). That is required for an
iterate: `Real::from_computed` mints `Sym::opaque(T::from_computed(x))`
(`crates/geom-core/src/sym.rs`), a point proposal a check admitted
within a band (`geom_core::solved`, DESIGN `[scalars]`), never an
enclosure of the iterated quantity over the box; read as one, the ± 0.4
tilted cut named a turn at 25 leaves where every member builds the
witness's decisions.

**What it loses.** The node does not record which kind an opaque is,
and two mints hold a true enclosure of their real over the box:
- `editor-core/src/analysis.rs`, `impl AxisScalar for Sym<T>`'s `axis`:
  `T::axis(lo, hi).map(Sym::opaque)`, a parameter with no identity, its
  interval of real width;
- `editor-core/src/mate/solve.rs`, the `Sym<Interval>` arm of
  `SolveScalar::solve_atan2`'s callers in its rows, `Sym::opaque` of a
  lane value (test code today; any production caller wrapping a lane
  interval would be the same kind).
A margin over either is read on its value alone where the door could
read it.

**What would close it**: an opaque minted from an enclosure says so in
its node (a kind in the content key, minted by a door that takes an
enclosure, apart from `from_computed`), and the walk reads that kind as
its interval. No document is measured that this costs.

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
