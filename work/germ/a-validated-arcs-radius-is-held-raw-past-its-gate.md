---
id: a-validated-arcs-radius-is-held-raw-past-its-gate
kind: issue
title: A validated profile arc's radius is decided positive at arc_radius and held raw, so each sweep that circles it re-mints a size it can only panic on
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P3
cost: M
---



Filed by GERM's `[sizes]` S5 lane (`germ/sizes-s5`).

## Measured

`profile`'s validation decides each arc's stored radius positive on the
run's band (`arc_radius`, `crates/profile/src/validate.rs`), and the
validated segment holds it as a bare `T` in `geom_core::Arc2`
(`profile::SegmentKind::Arc { arc, .. }`). S5 made `geom::Circle` hold a
`Size`, so `sweep::swept`'s `placed_segment_spec_about`, an infallible
builder with 25 callers, mints the arc's radius again through
`swept::validated_arc_radius`, which can only panic where the mint
refuses (`ARC_RADIUS_PAST_THE_BAND`): the profile's premise held raw
past its gate is the second place.

S3a's wall mint (`sweep::revolve`'s sphere and the extrude's cylinder,
`geom::Radius::new(arc.radius, band)`) re-decides the same fact under
`RevolveError::WallInvariant`.

## What a fix has to supply

The validated arc holding its radius as the `Size` (or the witness)
`arc_radius` decided, so the sweeps read it and mint nothing. The
profile crate is the owner of the type.

## Closed (2026-12-24, tracker clean-up): merged into `a-swept-arcs-radius-is-decided-at-the-profile-and-again-at-its-walls-witness`

Both ask for the same change: the validated profile arc holds its radius as the size its `arc_radius` gate decided, and the sweeps read it.
