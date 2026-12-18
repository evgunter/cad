---
id: four-spellings-of-an-aggregate-on-the-value-channel
kind: issue
title: Four spellings of 'this aggregate on the value channel': value_view, map_scalar(ValueChannel), on_value_channel, and twelve hand-written without_tangent methods
status: open
opened: 2026-12-13
priority: P3
---


Found by PR 9148's review (`a-dual-pierces-a-spline-face-on-the-value-channel`,
style Q1), 2026-12-13; filed by its fix pass.

## The finding

One operation, "this value with every scalar it holds taken to its
value channel" (`Real::without_tangent`), is spelled four ways:

1. `value_view()` (`geom/src/places.rs`' `value_views!` macro: `Curve3`,
   `Surface`, the NURBS curves and surfaces), borrowed where the
   scalar carries no tangent;
2. `MapScalar::crossed_to(x, &geom_core::lift::ValueChannel)` and
   `map_scalar(ValueChannel)` (`topo/src/copy_out.rs`, `Curve3`);
3. `on_value_channel` (`geom-brep/src/curve_face/cross.rs`,
   `line_patch.rs`, `half_angle.rs`);
4. hand-written `without_tangent` methods, twelve of them after PR 9148:
   `geom_core::Lever` (before it), and PR 9148's
   `geom::Line`, `geom_brep::{OutwardNormal, ReferenceNormal, ConicBend, ExtentBall}`,
   `topo::bound_side::{BoundSupport, ConicArc, FaceBend, FaceDatum}`,
   `topo::link::{metric::Reading, Round, Fan}`.

## Measured, 2026-12-13

`#[derive(MapScalar)]` (`crates/scalar-map-derive`) would write the
fourth family from the fields, then `crossed_to(&ValueChannel)` spells
them all. It needs `MapScalar` on every field type: `Vec3`, `Point3`,
`Mat3` and `UnitVec3` have it; `Lever` (a gated type:
`scripts/gates/lever-sources.sh` counts its doors), `OutwardNormal` and
`ReferenceNormal` (whose one constructor is the sense fold),
`geom::{Circle, Ellipse, Line}`, `ConicBend`/`BendBounds`,
`ExtentBall`, and `Band` (as a `HoldsNoScalar` leaf) do not. That is
about fifteen derives over four crates, two of them on types whose
construction a gate or a type guard holds, which PR 9148 did not take
on.

## What is owed

Choose one spelling and move the others onto it: most likely the derive
plus `crossed_to(&ValueChannel)`, with the gated types' maps argued
where they are added.
