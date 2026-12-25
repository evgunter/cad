---
id: one-polar-factor-truth-for-the-tests
kind: issue
title: The polar factor's double-double truth is spelled twice in tests (conic_oracle::exact polar, ssi::residual polar_truth) beside production enclose_rotation
status: open
opened: 2026-11-21
priority: P4
cost: E
---


## What

Two test oracles each spell the polar factor of a stored frame in double-double, `R = M(I − ½G)`:
- `crates/geom-brep/src/ssi/residual.rs:637` `polar_truth` (the certified-partner rows of PR 7131);
- `crates/geom-brep/src/curve_face/conic_oracle/exact.rs:148` `polar` (the conic rows' exact oracle).

Production reads the same rotation as an enclosure, `crates/geom-core/src/interval.rs:684` `enclose_rotation`. That is one truth, written twice for tests. Give the double-double polar factor one test-support home (geom-core's, beside `enclose_rotation`), and have both oracles read it.

Filed from the second delta review of PR 7131.

## 2026-11-22, PR 7323

The home this row asks for now exists:
`geom_core::test_support::polar_distance`. It reads a stored frame's
exact distance from its polar factor, by series on the exact Gram
defect, and the frame-rounding rows read it. The two oracles above
still spell the factor itself in double-double. Folding them is what
remains.

2026-12-17, PR 9494: both truths (`ssi/residual.rs` `polar_truth::column`, `conic_oracle/exact.rs` `polar`) now compute on the shared `geom_core::exact::Dd` rather than on private double-double types, which makes folding them cheaper. They are not folded yet.

- 2026-12-24 (tracker clean-up): P4, from P2: two spellings of a truth inside test oracles, code tidying with no reader outside them.
