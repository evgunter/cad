---
id: a-curved-partners-chord-certifies-at-rest-in-seconds
kind: issue
title: A sphere or torus chord on a spline wall costs 5 to 12 s to certify at rest in debug: the union of a ball across a loft wall takes 24 s where it refused in 7
status: parked
blocked_on: [a-node-arcs-chord-misses-its-at-rest-chart-image]
opened: 2026-11-12
priority: P2
cost: M
---


Filed by the `sectarms/spline-curved-at-rest` lane.

## What

The at-rest certificate of a sphere × spline or torus × spline chord
(`edge_nurbs::curved_nurbs_limbs`) is paid at every chord the join
mints and again wherever rest re-certifies the edge. Debug, local, one
run each, at the default ε:

| arc | the whole reading | one at-rest certificate |
|---|---|---|
| sphere, s = 0.01 (carry rows' wall) | 1.7 s | 4.9 s |
| sphere, s = 1 | 5.2 s | 5.9 s |
| cylinder, s = 1 | 0.23 s | 1.5 s |
| torus, s = 1 | 4.8 s | 12.1 s |

`loft_prism ∪ ball_poled_z(0.25, (0, 0.9, 0.1))`: 7 s on main, where the
first chord refused `Unimplemented`; 24 s now, to the containment
refusal past the join.

The certificate reads the whole carrier each time
(`carrier_net::carrier_span`: a spline spans its own knot domain), so
each chord cut from one carried arc pays for all of it.

## Where the time goes

Timed apart by both reviews of PR 6879 (opt-level 1, default ε, one
certificate of the rest rows' arc at s = 1):

| arc | the image (climb and per-sample hook) | limbs 1 and 2 | limb 3 | the certificate |
|---|---|---|---|---|
| sphere | 14 ms | 150 ms | 676 ms | 827 ms |
| torus | 12 ms | 93 ms | 1746 ms | 1840 ms |
| cylinder | 0.9 ms | 2.5 ms | 178 ms | 180 ms |

- **Limb 3 is 80 to 98% of it** (82%, 95% and 98% above). The image's
  climb, which this item first suspected, is about 1%.
- The tube has one box per span of the image. The climbed image has
  252 spans where the degree-1 image has 32, so a bent arc's tube reads
  eight times the boxes a plane's does.
- It is paid once per chord, on a carrier the trace already certified
  on its own knots, tube included (`ssi::certify_rung3`).

## What of it is avoidable

- **Once per carrier, not once per chord.** Every chord cut from one
  carried arc re-reads the whole arc's tube; a certificate keyed on the
  carrier and the pair would be read by each of its chords.
- **The tube's boxes hulled over runs of spans**, as the NURBS × NURBS
  lane's are (`PAIR_TUBE_BOXES`): 252 boxes of one image span each are
  finer than the theorem needs wherever a run's hull still excludes
  zero.

The plane's lane is the same shape at a tenth of the cost
(`a-carried-plane-spline-chords-at-rest-certificate-costs-half-a-second`).

## Parked (2026-11-17, SECTARMS orchestrator)

The at-rest image this cost is spent on is replaced by Ev's decision on
PR 7032: one image function on the carrier's own knots, with the
uniform 33-to-257-sample climb gone. Its build is briefed to measure
at-rest cost against main. Re-measure this row when
`a-node-arcs-chord-misses-its-at-rest-chart-image` closes.

## Re-measured on `sectarms/one-image-function` (2026-11-23)

Debug, local, one run each, default ε, the rest rows' arcs
(`spline_implicit::rest_rows`), after the wall's image became the one
function of the carrier (`carrier_image`) and limb 3 came to read the
wall's chart on its own cells before the certificate's grid:

| arc | the whole reading | the image alone | one at-rest certificate (was) |
|---|---|---|---|
| sphere, s = 0.01 | 1.7 s | 20 ms, 176 control points | 1.1 s (4.9 s) |
| sphere, s = 1 | 4.9 s | 56 ms, 556 control points | 3.5 s (5.9 s) |
| cylinder, s = 1 | 0.17 s | 0.9 ms, 4 control points | 0.024 s (1.5 s) |
| torus, s = 1 | 5.0 s | 23 ms, 219 control points | 1.9 s (12.1 s) |

The tube still has one box per span of the image, and the image holds
the carrier's knots, so a bent arc's certificate is still seconds. Each
chord still pays for the whole carrier.

## The tube hulls runs of spans (2026-12-21, PR 9744)

The second remedy above is built: `ssi::certify::chart_tube` hulls a
run of consecutive spans into one window while the run's hull stays
within its pad, a span wider than its pad a run alone. On PR 7537's head
at ε 1e-12 (`ci-tour`, opt 1) the teapot's recipe evaluation probed 496
tubes over 341 682 windows (about 690 a tube, `one_arc` 2615 s of
3671 s); with runs, 5 328 windows, `one_arc` 77 s, the evaluation 409 s,
the same call counts. The tour walk at 1e-12 went from 4993 s to 1378 s
locally (built at `c7fecb6`), its output identical once the output
directory's path is normalised; a walk of the PR's head `67bb83b` took
1540 s under load about 5, its output identical too. No verdict moved on
the tour; that is an observation, not a property, since a run's window
can prove where per-span windows refused as well as the other way.

The first remedy still stands. Counted by a hash of the support
(carrier, interval, band) at each `certify_branch` over a second, the
residual × NURBS lane's at-rest certificate (`residual_nurbs_limbs`) is
derived again for one support 2 to 5 times on the teapot's evaluation
and 6 times on the lily's wall 8, at `describe_intersection`,
`gate_new_edge` (mef, mekr), `graft_door`, `join_vertices_onto`'s
`reattach` and validate's `reattach`. A read by support as analytic
pairs have (`LocusCertificate`) would take each once. Two things make
it more than an extension: `cell_region` reads any held locus
certificate's `decided_miss` (it reads a spline lane's at the band
today), and the agreement pin re-derives every read in test builds,
which for a spline lane is the limb 3 walk again.

## What is left once this un-parks (2026-12-22)

PR 9744 merged (`ae84355f96`), so of the two remedies the tube over runs
of spans is on main. The other is owed: one certificate per support, read
by each chord cut from the carrier. The table's per-certificate times have
not been measured again since the runs landed.
