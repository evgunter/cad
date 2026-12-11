---
id: a-far-stated-square-walls-trace-rounding-drifts-its-fold-past-the-band-over-a-definite-sine
kind: issue
title: A square wall's trace, rounded at u·|o − c|, drifts its fold past the band over a crossing angle the band decides definite
status: open
opened: 2026-12-11
priority: P2
cost: M
design: true
---

Found by `oneround/sine-pose` (U5 of the re-posing census), which was to
decide the fold's crossing angle at the band in
`geom_brep::pair_section::torus_arms::square_folds`
(`crates/geom-brep/src/pair_section/torus_arms.rs`, `square_folds`) and
delete the trace's `slop` (`square_pose`, the same file) with the
`section_torus_square_wall_fold_drift` decision that reads it.

## The problem

`square_pose` sums the wall's trace `(e, z0)` in the meridian plane `Π`
from the stored operands, so each coordinate carries a rounding of about
`u·(|o − c| + |reach_along| + |w|)`. A fold is the trace circle `K`
crossing a tube circle at the angle `θ`, `sin θ = dist·half/(r·rc)`, and
that rounding moves the computed fold `rounding / sin θ` along both
circles. Decided at the band alone, with `sin θ` levered at the ball
(`torus::lever` from the fold) and Zero or undecided pinching, a fold
whose angle the band reads definite is still placed many bands off its
true crossing.

## The pose that breaks it

`topo`'s `section_cert_square_rows::a_pipe_along_the_cores_tangent_places_its_folds_within_the_band`
(`crates/topo/src/boolean/section_cert_square_rows.rs`): a torus about
`z` centred well off the origin with `R = 30` and `r = 9`, and a wall
along `x` of radius `r` whose trace `K` is `T₊` moved `δ = 1e-6` at
`30°` in `Π`. At `ε = 1e-9`, with the angle posed at the band and the
drift deleted, the angle reads definite and a fold witness stands
`1.6e-8` (16 bands) from its true fold, measured exactly against the
stored pose. No frame for the circle–circle crossing was found that
removes it: the trace's coordinates are differences of `~R`-sized
operands, and the crossing's sensitivity to them is `1/sin θ` whatever
frame they are read in. So `slop` and the drift's decision stay charged
as they were.


## Its two shares

The trace is summed plain, `e = ((o − c) + d·t)·across`. So part of its
rounding, `u·|o − c|`, is a far-stated offset read by hand, and
`geom::plane_offset` (`Real::difference_dot`) would remove that part.
What remains is the circle–circle crossing's own rounding. The centres'
gap `e − σR` and the foot `(d² + r² − rc²)/2d` are both of size `r`, so
that rounding is about `u·r`, and over `sin θ ≈ δ/r` it is about `2e-8`
in the breaking pose. That figure is an estimate; the variant with the
trace posed was not built or measured.
