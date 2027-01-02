---
id: two-elbows-on-one-circle-refuse-their-overlap-and-their-cut
kind: issue
title: Two elbows that start on one circle refuse every operation where they overlap, and every cut and intersection where they do not
status: open
opened: 2026-12-26
priority: P2
cost: H
---


Filed by the TANG nested-rim lane (PR 11498). Two solid tubes of radius 1,
each a quarter turn at bend radius 3, both starting on the circle
`x² + y² = 1, z = 0`, at ε 1e-9 on `620ab4c5381`:

| The second elbow | Answer |
|---|---|
| leaves the same way and bends the opposite way (180° about `z`) | `RimOverlapArmUnbuilt` in every operation and both orders |
| leaves the same way, its bend turned by 60° | `TangencyUnsupported`, the same |
| leaves the other way (an S) | the union builds, 29.60881320 (`3π²`). Each cut and each intersection refuses `FallbackExtentUnsupported`: the two tori are tangent along the circle, and "no crossing layer saw an event" |
| the first, slid 0.2 along `z` | `GermSectionUnbuilt`, `Carry(March(CellBudget { budget: 200000 }))` |

A rod and an elbow bent away from it answer the S's cuts and intersection (the
whole operand, and empty), so there it is only that both walls are tori. For
the other rows, `a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm`
builds the pair of a cylinder and a torus. Two tori that share a meridian have no
closed form listed yet: the factoring in
`crates/geom-brep/src/pair_section/shared_meridian.rs` is the cylinder's own,
and the two tori's cofactor has to be found first.
