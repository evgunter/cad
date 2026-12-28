---
id: a-spline-walls-row-is-bounded-over-its-carriers-whole-net-for-each-edge
kind: issue
title: A spline wall's row is certified over its carrier's whole net again for each edge, however short the edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by SECT's
`a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again`
(2026-12-24), when a chord on a spline wall came to store its section's
whole curve.

## What

A spline carrier's image on a spline wall spans the carrier's own knot
domain (`carrier_net::carrier_span`, `FittedLane::general_image`), and
`pcurve_cache::fitted_lane` bounds it over that whole domain
(`ssi::certify::subdivide`). The image is one function of the curve, the
wall and the band, and so is the bound, but `complete_pcurves`
(`topo/src/pcurves/mint.rs`, `nurbs_iso_derive` and
`admit_general_image`) asks for both once an edge, and holds neither for
the next edge of the same curve.

## Measured

Callgrind, `--release`, `f64`, a cone ∩ a lofted wall, main at
`8c8754a71a` against the chords stored whole: `PcurveCache::admit_fit`
1.25 → 2.12 × 10⁹ instructions, all of `complete_pcurves`
0.98 → 1.69 × 10⁹, in an operation of 15.3 × 10⁹ (27.7 × 10⁹ before, by
the edge proofs it no longer runs). It is 14 % of that operation, and 14 %
of a ball ∪ a lofted wall.

## What a fix has to weigh

The section component's locus certificate holds the wall's image already
(`locus_certificate`, `Prover::Charts`), derived by the same function, so
an edge that holds one could take its image from there. The row's bound
is another matter: it is the image's distance in the row's own metres
(`run_fitted_checks`), and nothing holds it over the whole curve.

## Read 2026-12-26 (nothing run)

What of the row's bound depends on the edge? In
`pcurve_cache::fitted_lane`, for a spline carrier on a spline chart, the
edge's interval `(t0, t1)` is read in two places: the containment test in
the image's domain, and `ssi::certify::chart_escape`, asked over
`(lo, hi)`. The hull's own work, `subdivide` over `carrier_chart_round`,
is given the carrier, the image, the chart, the grid (off the carrier and
the image's knots), the cuts and `escape.closed`, and no interval. So for
two edges of one curve, image and wall at one band whose `closed` pair
agrees, `subdivide` reads the same inputs and its result could be held. The
containment test, the escape and its limb stay per edge, as do the sampled
checks 1 to 3 (`fitted_defects`) and `off_placement`.

Whether `chart_escape`'s `closed` can differ between two edges of one image
was not read; as an input, it belongs in the key of whatever is held.
