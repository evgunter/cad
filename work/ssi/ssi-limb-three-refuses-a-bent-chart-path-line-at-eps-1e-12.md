---
id: ssi-limb-three-refuses-a-bent-chart-path-line-at-eps-1e-12
kind: issue
title: ssi: limb 3 refuses the bent-chart-path flat wall's line at mu 0.1 and eps 1e-12, its pieces stopping short of a carrier end
status: open
opened: 2026-10-06
priority: P3
refs: [limb3-carrier-ends-read-at-f64-points]
cost: M
---


(Filed by the transversality-lever lane, 2026-10-06; first seen by
lever B in the design fork, round 1.)

## What

`m5_pr7_ssi::a_flat_wall_whose_chart_path_bends_answers_as_the_plane_it_is`
(`crates/geom-brep/tests/m5_pr7_ssi.rs`, `bent_path_flat_wall`): the
plane `z = 0` cuts the flat wall `z = 1e-6·x`, `X` 1 cm, `κ` 0.8, in the
line `x = z = 0`. At ε 1e-12 and `μ` 0.1 the door refuses
`SsiError::TubeNotOneArc`: "at 19 rungs the uniqueness tube was a graph
but not proved one arc; at the narrowest, the pieces stop short of an
end of the carrier". `μ` 0 and 0.2 answer the line at the same ε, and
`μ` 0.1 answers it at 1e-9. The refusal is the same on main (chart
arm) and under every lever the fork measured, so it is not the lever.

The geometry is one straight branch between two side crossings, so the
refusal is wrong in the safe direction. The suspected cause, not
established, is the f64 read of the carrier's ends
(`limb3-carrier-ends-read-at-f64-points`): the end slice is read
within ε of a rounded end point, and at 1e-12 on a 1e-6 slope that
rounding is a sizeable part of ε.

The row runs `μ` 0.2 only, which answers at every ε below 1e-6; `μ` 0.1
reproduces this refusal with `bent_path_flat_wall(1e-6, 0.01, 0.8, 0.1)`.

## Repair shape

Find which end check fails (`one_arc::reaches_end` in
`crates/geom-brep/src/ssi/one_arc.rs` ~640), and whether enclosing the end
cures it; then add `μ` 0.1 back to the row.

- 2026-11-02 — moved from SSIMARCH to SSIARITH by `git mv` when SSIMARCH merged into SSIARITH, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SSIMARCH had fallen far under it).

## A second fixture (2026-11-03)

The μ 0.2 case of the same bent-path flat wall
(`crates/geom-brep/tests/m5_pr7_ssi.rs`,
`a_flat_wall_whose_chart_path_bends_answers_as_the_plane_it_is`) now
reaches the same shortfall at ε 1e-12, `TubeNotOneArc { cause: Short }`,
since plane × NURBS folded onto the 1×2 residual × chart trace
(SECTARMS, `sectarms/nurbs-implicit-arm-stage4a`, stage 4a/4b). The ℝ⁴
trace read it as one branch from the `v = 0` side to the `v = 1`; the
1×2 trace samples the line differently and its fitted carrier falls on
the far side of the same limb-3 edge. The row now covers two fixtures,
and the μ 0.2 row is pinned to the refusal with this file as its reason.

## Note 2026-12-26 (PR 11476)

ε 1e-12 is below the least admitted ε now. At that least, 1.37e-12, the
row run with `μ` 0.1 passes on PR 11476, which encloses the carrier's
ends. Whether that enclosure is what cured it was not checked: main was
not run.
