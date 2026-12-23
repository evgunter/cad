---
id: at-the-symbolic-scalar-a-cylinder-ruling-holds-no-coordinate-line
kind: issue
title: At the symbolic scalar a cylinder ruling's axial cos and sin terms are a symbolic zero that is no literal, so Pcurve::coordinate_line reads no line and the lift meets no corner at it where f64 and Interval read a column
status: open
opened: 2026-12-06
priority: P3
cost: E
---


Found and measured by EMBED's joint-lift unit (PR 8362, branch
`embed/joint-lift`).

## Finding

`geom_brep::pcurve_cache::derive_class`'s cylinder arm writes a ruling
(`Derivation::CylinderMeridian`) as `u: Channel::fixed_angle(..)`,
`v: Channel::Free { c: w·axis, a: form.a·axis, b: form.b·axis, l: form.l·axis }`.
For a line carrier `form.a` and `form.b` are zero vectors, so at `f64`
and `Interval` `a` and `b` are literal zeros and
`Pcurve::coordinate_line` reads the column `u = phase`. At `Sym<f64>`
and `Sym<Interval>` they are one symbolic expression (one node) whose
value is `0` but which is no literal, so `SpanLocate::plain_constant`
answers `None` (by its own doc, the conservative answer for a value that
carries more than its value): the image lies on no coordinate line. So
`topo::pcurves::Lift::corner` meets no corner at either end of it, and
`Lift::joint_point` and `Lift::exit_point` read the ruling's own end
through its map where `f64` and `Interval` read the meet of two held
values; `topo::chart_region::pcurve_entry` then takes the image by its
own straight form, entering at its own value, not at the joint; and
`Lift::runs` answers `NotHeld` for its loop. The reading differs by
scalar on one row.

## Measured

A probe at `PcurveCache::certify` (not the only door that makes a
stored row: `stretched`, `mirrored_v`, `restated` and the fitted,
general and projected certifiers were not probed), over the topo,
sweep, mesh and editor-core fast sets and the sweep injectivity suite:
82 such images in 15 tests, all cylinder rulings at the symbolic
scalar; 0 of 5827 harmonic rows in the tour's 85 stops. A second probe
in `coordinate_line` found one test reading any of them
(`sweep` `a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`),
through tier 3 → `material_sign` → `lifted_images` → `Lift::read`'s
stored line, which that path discards: no answer depends on it today.

## What a fix needs

Either the ruling's axial terms are written as structural zeros where
the class is a ruling (as `cylinder_rim_axial` writes a rim's), so the
symbolic scalar reads the column too; or the symbolic tier's reading is
the intended one and says so where `coordinate_line` is documented.
