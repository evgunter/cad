---
id: a-trim-corner-off-its-chart-is-measured-on-the-charts-extension
kind: issue
title: A trim corner past its chart's side is measured on the end span's extension without a charge, and whether it answers depends on the side
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Seen by LATHE's spline-repeats lane (2026-12-25), beside
`a-fitted-trim-a-rounding-below-its-wall-leaves-the-face-no-area`, which holds
a corner to its chart where it is off by no more than its own bracket and a
few roundings. This is what is left for one further off.

## Measured

`trimmed_patch_face_rounds` on the whole unit chart with one corner moved past
one side, its bracket a point and its envelopes zero, on the two charts of
`a_corner_a_rounding_off_the_chart_is_held_to_it`:

| Chart | Side | 1e-9 | 1e-3 | 0.1 | 0.5 |
|---|---|---|---|---|---|
| polynomial | `v` low | answers | answers | refuses | refuses |
| polynomial | the other three | answers | answers | answers | refuses |
| rational | `v` low, `v` high | refuses | refuses | refuses | refuses |
| rational | `u` low, `u` high | answers | answers | answers | answers |

## What the answer is worth

The flux is a true enclosure for the end span's polynomials run past the
domain, where there is no surface. The area takes the density of the chart
beside it (`AreaRule::by_density` clamps its window to the domain). Neither
charges anything for the part off the chart. The refusals are the area's
alone, from `QuotientBlocks::meeting`, which holds no block there.

In a body the part off the chart is paid for by its row: the certificate's
envelope is how far the image stands from the edge, in metres through the map,
and the lane charges it along the edge's length (`TrimChord::env`). So this is
the door trusting its caller, and no body is known to be measured wrong.
The certificate reads the same extension: it takes the wall's own
polynomials past the domain, measures how far the image leaves the rectangle
in metres, refuses past the tolerance, and adds the rest to the envelope
(`chart_domain_limb`, `ssi/certify.rs`, and `carrier_chart_round`'s caller in
`pcurve_cache.rs`). So the two agree on what stands past the side.

## Owed

One answer on every side and both charts: a corner whose whole bracket is
further off the chart than its edges' envelopes explain is refused by name.

## Since `quad/area-refines` (2026-12-26)

The area is read over the part of the trim box on the chart, so its rational
refusals no longer come from a missing block. A rational chart with a corner
off it by more than its rounding refuses by name, on every side
(`first_area`, `props/quad/trimmed.rs`): the two `u` cells of the rational rows
above now refuse too. The polynomial chart's cells were not measured again.
