---
id: the-sine-between-two-normals-is-spelled-beside-normal-sine
kind: issue
title: The sine between two surface normals is spelled at three production sites beside tangent::normal_sine, and a mutation script patches a spelling that is gone
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the review of PR 11005 and the lane that answered it (2026-12-25).

**The sine.** `|n₁ × n₂| / (|n₁||n₂|)` of two surface normals has a home,
`normal_sine` in `crates/geom-brep/src/tangent.rs`, whose doc says it is
spelled once for every reader of the jet's defect. The same expression is
written again in the same crate, by readers that build no jet:

- `classify_seam` in `dihedral.rs`, for its bracketed gate;
- `normal_angle_sine` in `edge_nurbs.rs`, a function of its own with its
  own account of poison;
- `decide_transversality` in `ssi/march.rs`.

What is owed is one function that all four call. The product of the two
norms is taken in the other order in `normal_angle_sine`, which is the
same number.

Searched for with `cross(..).norm() / (..)` over `crates/*/src`, so a sine
whose cross product or norms are bound to names first is not in this list.
`d₁ × d₂` of two curve directions (`injective.rs`) is another question.

**The script.** M1 of `crates/sweep/tests/r1_mate3_mutations.sh` replaces
`-(kappa_rel * sense_plus)`, which `material_kappa_rel` no longer spells,
so the block changes nothing and its rows stay green. Either the script
goes, being the record of one review, or its patches are matched again.
