---
id: a-cones-tip-severed-inside-the-rays-apex-shell-refuses-its-sort
kind: issue
title: A cone tip severed within the ray's apex shell refuses its piece sort: no ray from its witnesses reads against the cone's other piece
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by `inside/ruled-face-spline-bounds` (the fix of
`point-in-solid-refuses-a-ruled-face-a-spline-bounds`), which removed the
refusal that stood in front of it.

## Measured

A cone of base radius 1.2 and half-angle 30° less a ball of radius 0.05
whose section passes `d` from the apex, at ε 1e-9 and `d = 10⁻⁵`
(`crates/sweep/tests/a_ball_cut_from_a_cone_beside_its_apex.rs`,
`a_cone_less_a_ball_ten_microns_from_its_apex`):
`Pieces(Probe { shell: 3v1, source: RayExhausted })`. The same cut builds
at `d = 10⁻⁴`, and at `d = 10⁻⁵` with ε 1e-12. At ε 1e-6 the same thing
happens at `d = 10⁻³`, where the kept reading is
`curve_face_pose_cone_depth` in band.

The uncut cone reads the same way about its apex, so this is not the
splined face's. At ε 1e-9, over 96 points at each depth from the apex,
inside and through it on the mirror nappe, `point_in_solid` exhausts its
rays at all 96 at 1, 3 and 10 microns, answers 16 at 6·10⁻⁵, 76 at
10⁻⁴, 92 at 1.5·10⁻⁴ and all from 2·10⁻⁴ on.

## Why

A ray from a point `r` from the apex meets the cone at a depth of about
`r²` over its reach (`curve_face_pose_cone_depth`), so every ray reads in
band within about `√(K·ε·slant)` of the apex, `1.5·10⁻⁴` here
(`bool2_cone_doors::the_clamp_floor_clears_the_apex_escalation_shell`
measures the law). The ball severs a tip of size about `d`. Read, not
traced: with `d` inside the shell, every witness of the tip lies inside
it too, and `stands::witness_insides` has no ray that decides.

## What would close it

A point near the apex but clear of the cone in metres decided without a
ray through the apex's neighbourhood: the cone's own signed distance at
the point (`|v| sin α ± …`, metres against the band), or a ray aimed
across the axis whose crossings are read as separate points rather than
by the discriminant's depth.

## Not closed by the apex's own reading (2026-12-26)

A ray through the apex of a cone whose face stops short of it is no longer
set aside (`importgate/conic-cut-cones`), which places a point at the apex of
a frustum. This row is a point near the apex and off it: the ray's two roots
are then apart by more than the band, the depth still reads in band, and the
ray is set aside as before.

It is not about severed tips alone: it holds near the missing apex of any
cone face that stops short of it. In PR 11758's review, 95% of 3,188 points
from 1 to 1000 ε off such an apex refuse at 1e-9 (99.5% on main).

## Both cuts measured above build now (2026-12-27, ONEROUND)

At ε 1e-9 and `d = 10⁻⁵`, and at ε 1e-6 and `d = 10⁻³`, the cut builds
at its closed-form volume, through tier 3 and every membership point, and
`a_ball_cut_from_a_cone_beside_its_apex.rs` holds both to that. A merge
between `bd5841b8f6` and `de6ace751c` moved the first; which was not
traced. `point_in_solid` about the uncut cone's apex was not measured
again.
