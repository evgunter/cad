---
id: a-surface-of-revolution-is-refused-at-import
kind: issue
title: STEP import refuses every SURFACE_OF_REVOLUTION as an unsupported entity, so a spheroid the kernel writes cannot be read back
status: open
opened: 2026-11-22
priority: P3
cost: M
---



Filed by PROFILE's cut of the ovoid build (PR 7289), 2026-11-22.

## What

`step-import` has no reader for `SURFACE_OF_REVOLUTION`
(`git grep SURFACE_OF_REVOLUTION crates/step-import` is empty), so it
falls to `StepImportError::UnsupportedEntity` (`crates/step-import/src/entities.rs`).
`docs/STEP-BANK.md` lists two bank files that carry the entity
(`framework/FW13_camera_module.stp` and `freecad/Schenkel.stp`, four
each).

It matters more once OVOID's `a-spheroid-writes-exact-step-as-a-surface-of-revolution`
lands: the kernel will write a spheroid as `SURFACE_OF_REVOLUTION` over
an `ELLIPSE`, and its own file will not read back.

## The fix, as far as it is written

Read the entity, and recognise the cases that are kinds (a line or
circle swept about an axis is a cylinder, cone, sphere, torus or
spindle sheet; an ellipse centred on the axis with a principal
direction along it is a spheroid); the rest is an exact rational NURBS
or a typed refusal.

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Two reach this refusal:

- `fusion-energy/cad_to_dagmc` @ `f4707ca4f087`, `tests/single_volume_thin.stp` (Open CASCADE 7.5; MIT; sha256 `a7baa008f879`)
- `gumyr/build123d` @ `a57e0e9de57b`, `docs/tutorials/M6-1x12-countersunk-screw.step` (Open CASCADE 7.5; Apache-2.0; sha256 `9498de2cbece`)

- 2026-12-26 — **How the kernel writes a spheroid** (OVOID, `ovoid/spheroid-step`), in one of two forms, always turned about an `AXIS1_PLACEMENT` at its centre. **Longer than wide**: the whole meridian `ELLIPSE`, `semi_axis_1` the equatorial radius along the placement's `ref_direction`. It crosses the axis, so the surface is covered twice, and `same_sense` is against the normal on `|v| ≤ π/2`, which points outward. **Any other**: the half meridian from south pole to north, a rational quadratic `B_SPLINE_CURVE_WITH_KNOTS` of two spans with weights 1, √½, 1, √½, 1, whose normal points outward throughout. A reader that makes a `Surface::Spheroid` of it has to recognise the arc, with its centre at the middle of the two end points and its radii read off the control points. `spheroid.step`, `spheroid_wedge.step` and `spheroid_zone.step` in `crates/step-export/tests/fixtures` are such files, pinned as refused in `crates/step-import/tests/tier_gate.rs`.
