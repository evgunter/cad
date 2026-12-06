---
id: a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12
kind: issue
title: A rim arc standing 0.75 ε off its wall refuses at ε 1e-12 on its own image: the image misses the corner where its foot path lands on the wall's side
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
did while the image allowed itself a quarter of the carrier's standoff.
PR 7758's decision deletes that share.

The arc runs from the wall's rim back to it. A carrier standing off the
wall has a foot path that lands on the rectangle's side short of each
end and runs along it, with a corner at the landing. The image misses
the corner by 7.86e-14 m, past its share of the band (6.25e-14 m), at
every one of its 24 rounds: a knot at a span's middle never reaches the
corner, and the cap refuses `Limb { ImageMiss }`. The row accepts that
reading at `ε ≤ 1e-12` for that one case and names this item. At
`ε = 1e-9` and `1e-6` the case certifies.

## Tried

A break at the landing, found as a wall knot line's crossing is found
(`carrier_image::crossing`, one foot on the side and its neighbour
not). The image then settles in one round and limbs 1 and 2 hold, but
limb 3 refuses `TubeNotOneArc { cause: Unlinked }`, at `1e-12` (18
rungs) and at `1e-9` (15 rungs) too, where the case certifies without
the break; and
`m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent`
moved to `ImageMiss`. Taken out again. Why the tube does not link past
such a break was not read; the image's last span then lies along the
rectangle's side
(`work/splice/a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary.md`
is the pair lane's item of that shape).

## Done when

The case certifies at `1e-12`: the image resolves the landing (a break
there that limb 3 links across, or a foot path that does not corner),
and the row's arm goes.


## Two more readings of the same corner (2026-12-06, PR 7537)

After the branch took `origin/main` at `b1084de9d6`, at
`CAD_TOLERANCE_EPS=1e-12`:

- the same row's case with the wall `1.25 ε` off reads
  `Limb { ImageMiss, 7.91e-14 }` where the row expects the on-locus
  residual to escalate. It reads so with `settle`'s old acceptance put
  back too, so the merge moved it and not that change. The row's arm
  covers `0.75 ε` and `1.25 ε`.
- `carrier_image_rows::an_arc_starting_within_the_band_short_of_a_seam_is_imaged`,
  the circle starting `1e-12` rad short of the closed wall's seam: its
  start is read in the band, its path lands on the side, and the image
  is refused `ImageMiss` at the cap. The row accepts that refusal for a
  start past a tenth of the band.

