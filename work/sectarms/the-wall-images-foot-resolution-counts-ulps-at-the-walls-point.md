---
id: the-wall-images-foot-resolution-counts-ulps-at-the-walls-point
kind: issue
title: The wall image reads its own miss to a count of ulps at the wall's point: a rounding charge owed a re-posing
status: open
opened: 2026-11-23
---


Filed by the `sectarms/one-image-function` lane, which wrote the site.

## What

`geom_brep::carrier_image::resolution` reads the length `f64` resolves
at a wall point as `RESOLUTION_ULPS · f64::EPSILON · max|coordinate|`
(64 ulps). It has one reader, `miss`: an image's miss of the foot path
under that length asks no knot, since the two wall points the miss is
read between are each evaluated no finer.

It exists for walls far from the origin. At 500 m the miss is read
between two wall points each resolved to about `1e-13` m, and a miss
under that is rounding the image cannot refine away:
`m5_pr7_ssi::a_far_plane_wall_pair_certifies_or_refuses_by_scale` goes
red without it (`CertificateLimb { ImageMiss, 4.1e-13 }` at the cap).
Its width is pinned from below only: 0 is red, 64 to 1e6 is green.

It is a rounding charge at a site outside `geom-core`
(DESIGN `[simple.conditioned]`), listed `re-pose` in
`scripts/gates/bare-rounding-sites.tsv`.

A second reader, in `settle`, accepted an unsettled iterate within that
length. It is gone (the sections below): a foot is the projection's
acceptance alone.

## Done when

The image's miss is read with no ulp count of its own: against a bound
on the wall's evaluation at the two points it is read between, charged
where `geom-core` charges rounding.


## Removing it, tried (2026-11-25, PR 7537's fix pass)

With both readers gone the two rows above go red:

- `m5_pr7_ssi::a_far_plane_wall_pair_certifies_or_refuses_by_scale` at
  500 m: `FootPointInconclusive { t: 0.441, last_distance: 1.15e-13 }`.
  With `settle`'s floor kept and `miss`'s removed it reads
  `CertificateLimb { ImageMiss, 4.1e-13 }` at the cap, which now always
  refuses.
- `plane_nurbs_readings::the_plane_reads_the_kilometre_foot_frontier_on_both_sides`
  at 1000 m: `FootPointInconclusive { t: 0.82, last_distance: 1.99e-10 }`.

Both rows certify a pose the trace certified before, so the floor stays
until the projection's acceptance is posed at the wall's own scale. Its
width is still pinned by nothing: 64 to 4096 is green.


## One reader gone (2026-12-06, PR 7537, after the start was built)

`settle` no longer accepts an unsettled iterate: a foot is the
projection's acceptance alone. With the path entered through the
inversion and each foot held to the band, both far rows certify without
it, at the default ε, 1e-6 and 1e-12.

`miss`'s floor stays, and is the item now. With it removed
(`RESOLUTION_ULPS = 0`),
`m5_pr7_ssi::a_far_plane_wall_pair_certifies_or_refuses_by_scale` at
500 m reads `CertificateLimb { ImageMiss, 4.67e-13 }` at the cap: the
miss it samples there is 4.2 ulps of the wall point's 500 m coordinate,
the rounding of the two wall points it is read between, which no knot
reduces. That row is red with no floor and green at 64 ulps; nothing
pins the floor's upper edge.

