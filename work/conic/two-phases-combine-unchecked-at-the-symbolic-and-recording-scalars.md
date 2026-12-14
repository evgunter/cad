---
id: two-phases-combine-unchecked-at-the-symbolic-and-recording-scalars
kind: issue
title: A conic polynomial's two placements combine without the phase check at the symbolic and recording scalars
status: open
opened: 2026-12-14
priority: P3
cost: E
---

Filed by the CONIC orchestrator at PR 9150's merge, from its first reviewer's third delta read (note f2, by inspection; probes on `conic/review-9150-r1` at `4fb0eb56`, `analysis/review-9150-r1/delta3/`).

## The finding

`ConicPoly::one_placement` (`crates/geom/src/curves/conic/polynomial.rs:408`) asserts that two polynomials it combines are formed about one placement. For two arc-held polynomials it compares their phases with `!x.same_value(x) || x.same_value(y)` on `without_tangent()`: a scalar that cannot say a value equals itself passes the check.

That is meant for a scalar with no value comparison. But `Sym::without_tangent` stays a `Sym` and `Probe::without_tangent` is `self`, and both answer `same_value` `false` by their own impls (`crates/geom-core/src/sym.rs:5419`, `crates/geom-core/src/k_stats.rs:2333`). So at the symbolic scalar and at the recording scalar the phase comparison is skipped, and two polynomials about different phases would combine silently there. At `f64`, `Interval` and the duals the check holds.

Nothing combines two phases today, so no trace is known wrong. A symbolic or recorded trace that did would be read as one placement's.

## What would close it

- The check reads the phase's stored `f64` (or its `Sym` value's identity), not `same_value`, at those two scalars.
- Or the two impls answer `same_value` on their own value.

Either way, add a row that combines two phases at `Sym` and at `Probe` and fails loud.
