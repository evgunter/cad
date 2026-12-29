---
id: a-bar-bent-on-nearly-equal-rings-or-with-a-side-or-corner-just-past-the-band-does-not-re-import
kind: issue
title: A bent bar of straight sides whose two rings are nearly equal, or whose section has a corner or a slant just past the band, finishes and exports and refuses to re-import
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Found by the review of PR 10552 (`review/PR-10552/report.md` on
`importgate/review-polygon-bends`, MINOR 4), and run again on that PR's
branch with the review's probes. None is a regression: the polygonal bars
did not come back at all before it, and the square bar goes through
readings that it did not change.

`[tolerance.boundary]` (`docs/DESIGN.md`, whose *Not yet* list links this
row) promises that these files import. Each body below is a `path_sweep`
of ours that finishes at rest, exported and read back at the ε it was
built at. Sizes that are not listed come back, or `path_sweep` itself
refuses them.

## Two bends of nearly equal rings

A quarter turn on a ring of 1 m, then 0.5 rad to the same side on a ring
of 1 m + d. d was 3e-9 to 1e-3 m.

| ε | section | d that refuses | the miss import reads |
|---|---|---|---|
| 1e-9 | square of 0.4 m | 3e-8 and 1e-7 m | 2.96e-9 and 1.33e-9 m |
| 1.37e-12 | that square | 3e-9 to 1e-5 m, every d tried | 2.96e-8 down to 8.9e-12 m |
| 1.37e-12 | hexagon of 0.25 m, turned 0.2 rad | 3e-9 to 1e-4 m, every d tried | 1.0e-11 m at 1e-5, 1.4e-12 m at 1e-4 |

(1.37e-12 is the least ε, `.config/least-eps`. Where the hexagon's d is
1e-6 m or less the edge reads clear of the ruling, and the refusal is the
section's: two cones of one aperture on parallel axes.)

The square's miss times d is constant, about 1e-16 m²: one rounding, divided by the
distance between the two axes. A joint's line is placed from the line
through the two axes, which turns freely as they near each other. The pipe
of two nearly equal bends refused by the same loss, until PR 10588, in the
section circle's reading. Here it is in `geom_brep::tangent_locus`, for
the square's cylinders, and in `geom_brep`'s `shared_ruling`, for the
hexagon's cones. PR 10588 changes neither.

## A corner just past the band

A side of the section with its middle pushed out by h, on one bend. h of
1e-8 m refuses at ε 1e-9 (an edge misses by 1.70e-9 m), and 3e-9 to 1e-6 m
at ε 1.37e-12 (2.8e-9 down to 8.8e-12 m). The two cones that meet there cross
at a slight angle, so the circle's place along the axis is a rounding over
that angle.

## A side just off parallel or square to the bend's axis

A square of 0.4 m, one side sloped by h over its length:

| ε | the side is nearly | h that refuses | where |
|---|---|---|---|
| 1e-9 | parallel to the axis | 1e-7 m into a straight | the cone's section with the plane is undecided |
| 1.37e-12 | parallel to the axis | 1e-4 m into a straight | the same |
| 1e-9 | square to it | 3e-8 m into a straight | the at-rest gate: whether two parts touch |
| 1e-6 | square to it | 1e-5 m, both | the at-rest gate |
| 1e-9 | square to it | 1e-9 m into a second bend | the edge's distance from its built curve is ε to eight digits |

The first two have the cone's apex far off (1e3 m and more), where one rounding
is the size of ε. The next two are the at-rest gate's, on the same body
that it passed before the export. The last is read Zero and Positive
alike to within the certificate's own width.

## What would close it

Readings that are well posed there. The joint of two walls that nearly
coincide is placed where the edge is, as a pipe's is: `geom_brep::shared_curves`
lists its circle at the printed place (`SharedCurve::as_printed`, PR 10588), and the at-rest gate reads the imported
body as it read the native one. The three may be split.

Done when each body above re-imports with its volume at its ε, and the
link in `docs/DESIGN.md` is gone.
