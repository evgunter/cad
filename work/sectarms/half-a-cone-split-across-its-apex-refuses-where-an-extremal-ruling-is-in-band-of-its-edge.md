---
id: half-a-cone-split-across-its-apex-refuses-where-an-extremal-ruling-is-in-band-of-its-edge
kind: issue
title: Half a cone, split through its apex square to its flat face but for a few eps, refuses SliverSector: the plane's extremal ruling reads in band of the fan's edge
status: open
opened: 2026-12-24
priority: P1
cost: M
---


## What

A cone of base radius 1 and height 1, halved by a plane through its axis,
then split by a second plane through its axis square to the first but for a
turn of `kε` about the axis. At `k = −5`, at every ε row (1e-6, 1e-9 and
1e-12), the second split refuses

`Reduce(SliverSector { .. Escalated(margin −5.0ε, ApexSectorRead::Window) })`

at the apex. Found on `sectarms/nurbs-cone-arm-4` by a row written for the
fan's divider; the row stopped at its first tilt, so the other tilts are
not measured. By the band it is every turn of 1 to 10ε either way.

## Why

`sector_shape::apex_extrema_inside` keeps the plane's extremal rulings that
lie strictly inside the fan. One within the band of the fan's edge is that
edge, whose side is read already; one *in* the band refuses
(`ruling_chord(..).map_err(rung)`). The fan here spans a half turn, so
its edges lie where the extremes of a plane square to it do.

Neither answer changes the side: beside an extreme, the plane's side
varies by the square of the angle between, `(10ε)²` at most. So cutting
the fan there and not cutting it give the same sides, and the in-band
reading need refuse nothing. A cut would make a piece narrower than the
band, so leaving it out is the likely fix. The partner-cone and
cone-against-plane extremes (`Star::refine`) are read by the same rule
and want the same look.

## Not this

The fan's own divider, which stood along the plane in this pose too, is
placed clear of it since the same branch, held by
`a_divider_stands_clear_of_its_partner::a_wide_cones_fan_splits_along_its_middle`.
A partner *cone's* trace in a flat corner is still not among the
directions a divider is placed clear of (`star::place::Around::with` takes
plane faces and tangent planes only); no pose is known that needs it.
