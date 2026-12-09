---
id: a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12
kind: issue
title: A rim arc standing 0.75 ε off its wall refuses at ε 1e-12, where limb 3 does not link its tube along the side its image runs on
status: open
opened: 2026-11-30
---


Filed by the `sectarms/one-image-function` lane (PR 7537), which moved
the reading. By PR 7032's rule ("if the function refuses where the march
did not, that is a defect of the projection: stop and report it") this
is reported in that PR's body and handed back, not papered over.

## What

`geom-brep`'s
`pair_section::spline_implicit::rest_rows::the_stand_off_is_decided_on_the_runs_band`,
the sphere's arc at `s = 0.01`, the wall pushed `0.75 ε` off it, at
`CAD_TOLERANCE_EPS=1e-12`: the row expects the edge to certify, and it
reads `PlaneNurbsRefusal::TubeNotOneArc { rungs: 18, cause: Unlinked }`.
The row accepts that reading for that one case and names this item. At
`ε = 1e-9` and `1e-6` the case certifies, and at `1e-12` the case with
the wall `1.25 ε` off escalates on the on-locus residual, as the row
expects.

The arc runs from the wall's rim back to it. A carrier standing off the
wall has a foot path that lands on the rectangle's side short of each
end and runs along it, pressed against the side, with a corner at the
landing. The image holds that path: where knots at its spans' middles
do not bring it to the corner by the cap, it is built again with a
break at each landing (`carrier_image::landing`), and limbs 1 and 2
hold. Limb 3 then does not link its tube: the image's last span lies
along the rectangle's side
(`work/splice/a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary.md`
is the pair lane's item of that shape). The certificate climbs 18
rungs before it refuses, about four minutes in a debug build.

## What this was

The image alone used to refuse here (`Limb { ImageMiss }`, the corner
missed by 7.86e-14 m at every round), and the second review of PR 7537
found that refusal was a class at every ε: a line overrunning an open
side by half the band's zero up to nine of them, and a closed wall's
circle starting that far short of its seam, were refused `ImageMiss`
too. The image now holds each
(`carrier_image_rows::a_line_overrunning_an_open_side_is_pressed_against_it_within_the_band`,
`…::an_arc_starting_short_of_a_seam_is_pressed_against_it_within_the_band`,
green at the default ε, `1e-6` and `1e-12`). Those two rows read the
image alone; no row reads such a carrier through limb 3 but the one
above.

The break is taken only where the middles miss at the cap, because a
break at every landing moved a case that certifies: the same sphere's
arc `0.75 ε` off at `ε = 1e-9` then read `TubeNotOneArc { Unlinked }`
at 15 rungs, where it certifies on an image that rounds the corner
within its share of the band.

## Done when

The case certifies at `1e-12` and the row's arm goes: limb 3 links a
tube whose image runs along a side of the wall's rectangle. A break at
every landing can then be taken at once, and the image is no longer
built twice.
