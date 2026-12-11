---
id: a-wall-image-refuses-a-carrier-along-a-crease-of-its-wall
kind: issue
title: A wall's image refuses a carrier along a crease of its wall, or through a collapsed side, as a foot not read: the all-answers inversion reads no foot on a line the wall is only continuous across
status: open
opened: 2026-12-09
---



Filed by the `sectarms/one-image-function` lane (PR 7537), from its
second review.

## What

`geom::NurbsSurface::invert_within` reads a foot where the distance is
stationary in the chart, or where the projection clamps it to the
chart's rectangle. On a knot line the surface is only continuous across
(a knot of multiplicity at least the degree), the nearest point of the
surface can be on the line and stationary on neither side: the distance
falls toward the line from both. Newton from either side does not
settle there, the door reads no foot, and it reports the cells beside
the line as unsettled (`crates/geom/src/surfaces/inversion.rs`, "A
surface that is only continuous across a knot line"). It does not prove
those cells empty: a side of a cell on such a line is treated as a side
a foot may be clamped to.

So `geom_brep::carrier_image` refuses, as `ImageRefusal::Foot`, three
carriers that lie within the band of their wall:

- a line along the ridge of a tent (degree 1 across the ridge), a
  twentieth or a half of the band's far edge above it. On the ridge
  exactly it is imaged;
- a line from the apex of a wall with a collapsed side: beside the apex
  the path's projection does not settle;
- a line on a floor with a crease of another sheet of the same wall
  hung within the band over it. The refusal owed there is an ambiguous
  branch (two sheets within the band); it reads as a foot not read.

Rows, pinned as they read:
`carrier_image_rows::a_carrier_along_a_crease_or_through_an_apex_is_a_foot_not_read`,
`carrier_image_rows::a_crease_within_the_band_of_the_carriers_sheet_is_not_passed_over`,
and `geom`'s `surfaces::inversion::a_foot_on_a_crease_is_reported_unsettled`.

Why not fixed in that PR: a foot on a crease is the least point of the
distance over one cell with its sides, which needs a minimiser held to
a cell (the projection is held to the whole rectangle), and then a rule
for when the two sides' least points are one foot. The continuation
(`carrier_image::follow`) needs the same at a crease the path runs
along, and a rule at a collapsed side.

## Done when

The inversion reads a foot on a line the surface is only continuous
across, and beside a collapsed side; the three carriers above are
imaged, or the third refused as an ambiguous branch; and the rows say
so.
