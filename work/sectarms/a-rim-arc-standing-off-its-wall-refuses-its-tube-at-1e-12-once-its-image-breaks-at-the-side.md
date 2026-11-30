---
id: a-rim-arc-standing-off-its-wall-refuses-its-tube-at-1e-12-once-its-image-breaks-at-the-side
kind: issue
title: A rim arc standing 0.75 ε off its wall refuses limb 3 at ε 1e-12 once its image breaks where its foot lands on the wall's side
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
end and runs along it, with a corner at the landing.

- With no break there, the image misses the corner by 7.86e-14 m, past
  its share of the band (6.25e-14 m), at every round: a knot at a span's
  middle never reaches the corner, and the cap refuses `ImageMiss`.
- With a break at the landing (`carrier_image::crossing`, built in the
  PR), the image settles in one round, limbs 1 and 2 hold, and limb 3
  refuses `TubeNotOneArc { rungs: 18, cause: Unlinked }`.

The row accepts the second at `ε ≤ 1e-12` for that one case and names
this item. At `ε = 1e-9` and `1e-6` the case certifies.

Not read: why the tube does not link. The image's last span past the
break lies along the rectangle's side, where the tube's windows are cut
(`work/splice/a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary.md`
is the pair lane's item of that shape).

## Done when

The case certifies at `1e-12`, or the tube's refusal there is shown to
be the right answer for a carrier standing off its wall along a side,
and the row's arm goes.
