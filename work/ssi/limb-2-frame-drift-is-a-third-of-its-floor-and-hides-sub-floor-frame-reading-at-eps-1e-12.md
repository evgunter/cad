---
id: limb-2-frame-drift-is-a-third-of-its-floor-and-hides-sub-floor-frame-reading-at-eps-1e-12
kind: issue
title: plane × NURBS limb 2's rounding floor has no stated scale: it drifts under rotation and translation, and does not shrink with the model
status: open
opened: 2026-10-03
priority: P3
cost: M
refs: [3964]
---

## What

`crates/topo/tests/rigid_map_near_eps_plane_nurbs.rs`,
`the_certificate_re_derives_within_rounding_under_a_rotation`, reads
`geom_brep::plane_nurbs_limbs` on a plane × rational quarter-cylinder
pair seated and under 32 rotations about the origin. Limb 2
(`hull_sup`, derived in `ssi::certify::certify_branch` from
`geom_core::spline::compose::tensor::coefficient_norm_bound`) moves by
at most, in metres:

| ε     | worst `|Δ hull_sup|` | of the δ = 0 floor (3.242e-14) | of the pinned `FLOOR` (4.2e-14) |
|-------|----------------------|--------------------------------|---------------------------------|
| 1e-12 | 9.9e-15              | 0.306                          | 0.236                           |
| 1e-9  | 1.25e-14             | 0.385                          | 0.297                           |
| 1e-6  | 1.02e-14             | 0.316                          | 0.244                           |

The drift does not scale with the field, so the row states it against
`FLOOR`. The cost shows at ε 1e-12, where `FLOOR` is 4% of ε: on top of
the honest 0.24, a frame-dependent error up to about 0.76 of `FLOOR`
(3.2e-14 m, about 3% of the bound) still passes. Measured: a
per-coordinate fold over a cell's coefficients in
`coefficient_norm_bound` (≈0.1%) and a `1e-3·|z|` and `1e-2·|z|` leak
into each coefficient's norm are
all green at 1e-12 (the last reads 0.43 of the δ = 0 floor). All of them are red at 1e-9 and 1e-6.

**Limb 1 has the same limit, from rounding alone.** Limb 1 is
`|S(u*, v*) − C(t)|`, compared with the closed-form field to
`ROUNDING_ULPS` = 4 ulps of the coordinate scale √3, about 1.5e-15 m.
At ε 1e-12 the field is about 2500 of those ulps, so a frame-dependent
limb-1 error under about 0.15% of the field is not resolved there: a
`1e-3·|r.x|` leak reads 3.44 ulps (green) and dropping `r.z` reads
4.47 (red by 1.12×). This part is not a kernel defect and has no fix
in f64; it is recorded so the 1e-12 row is not read as guarding more.

**Where limb 2's drift comes from: rounding, per the translation
measurement.** Under a translation the drift follows the coordinates'
magnitude (5.6 to 8.2 floors at 1 km; below),
which points at the rounding of the re-derived chart image
(`edge_nurbs::chart_image` refits the pcurve in every frame) and of the
composite's interval enclosure, not at a reading of the field. Which of
the two, and whether the rotation drift can be brought to rounding of
the coordinates (about 1e-15 m here), is the work. A drift at that
level would let the row resolve a limb-2 frame-reading defect at
ε 1e-12 as well.

**Re-measure first (2026-12-24).** Every number on this row, those merged below included, was taken on the chart image that PR 7537 deleted.

## Merged from plane-nurbs-limbs-under-translation-drift-with-the-coordinates

The row tests rotations about the origin and no translation. Measured on PR 3964's review, translation `tr` at model scale `s`, epsilon 1e-9:

- Limb 1 stays within 1.74 ulps of the image's coordinate scale everywhere tried. Read from the seated wall, as the test does, it is 8 to 11 ulps at `tr = 10·s` and 690 to 870 at `tr = 1e3·s`.
- Limb 2 moves by 0.26 to 0.40 of its floor up to `tr = 10` m, and by 5.6 to 8.2 floors at 1 km. Several images refused there because the foot-point projection did not converge (`project-eps-point-is-absolute-so-a-km-model-refuses-off-geometry`, fixed since by PR 9446).

Owed: state both widths against the image's coordinate scale, then add translations of `10·s` and larger to the test.

## Merged from plane-nurbs-limb-2-floor-has-an-absolute-part-that-does-not-shrink-with-the-model

The floor at `δ = 0`, epsilon 1e-9: 4.998e-14 m on a 1 mm model against 3.242e-14 m on a 1 m one, about 1500 times what scaling would give. On a millimetre part at epsilon 1e-12 the floor alone is 5% of epsilon. The candidates are an absolute constant in the image's fit, or the enclosure's widening; which is unmeasured.
