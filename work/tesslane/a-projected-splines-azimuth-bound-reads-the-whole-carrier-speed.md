---
id: a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed
kind: issue
title: a projected image's speed bound reads the carrier's whole speed over its least lever: several times the image's on splines, and about x/d on a circle past its approach to a pole
status: open
opened: 2026-12-02
priority: P2
cost: M
---


Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(branch `tesslane/projected-spline-trims`), on the orchestrator's ruling
of 2026-12-02 that its bound is built in the lever form alone.

## What

`geom_brep::Pcurve::speed_bound` bounds a projected image's azimuth speed
by the carrier's whole `sup|C′|` over the least distance from the chart's
axis (`speed::projected_speeds`, per knot span for a net). It is attained
only where the carrier moves along the azimuth's gradient at that
distance. The chart map's own derivative, `u′ = (x·y′ − y·x′)/ρ²` read on
a span's position box and hodograph box, is the tighter form; the same
holds for the second channel on a sphere and a torus.

## Measured (2026-12-02, ε 1e-9, δ 2e-2 to 2e-4)

The lever form alone against the per-axis smaller of the lever form and
the chart-map form (the second read in plain `f64` by a probe that did not
ship), over cylinder × ball at four poses, ball × donut, donut × rod, cone
× rod, cone × ball, and a thin rod by and round a ball's pole, every op:

- **Triangles per body**: equal on every body but three. Cone × ball, the
  union and cone ∖ ball: +0.4% (534 against 532 at δ 2e-2). The thin rod
  round the pole, the union: +0.7% (1150 against 1142 at δ 5e-3). The
  thin rod round the pole, rod ∖ ball: **+6.7% at δ 2e-2 (128 against
  120)**, +1.2% at 5e-3 (332 against 328), 0 at 1e-3 (1260), +0.1% at 2e-4
  (5536 against 5528).
- **Chords per edge**: every face's largest edge count is the same under
  both readings on every body, and within 1 of what the sampled speed
  asks (58/58 against 58; 116/116 against 116; 71/71 against 71 on a
  sphere and against 69 on a torus; 13/13 against 12; 3593/3593 against
  3592). The largest difference on any edge is on the thin rod round the
  pole: two arcs whose lever bound reads 8.447 where the image's azimuth
  moves at 5.392, 13 chords against 8 (14 against 9 on the union's
  face). Neither is its face's largest (15 and 17).
- On the turned ball's latitude the lever form reads 6.49 where the image
  moves at 3.53, and on the teapot's torus azimuth 1.27 where it moves at
  0.16; neither sets its edge's count.

## On conic arcs (2026-12-05, PR 8033's delta review)

With the lever no longer following the frame's turn, what is left on 3,000 kernel-minted conic arcs (28,434 asks; small circles of a sphere, plane sections of a cylinder) is this row's looseness: a bound up to 176.7 times the image's azimuth speed and 496 times its second channel's. The worst is a sub-span 0.04 of a knot span wide of a 153° arc of a small circle of the unit sphere, where the azimuth moves at 0.038 and the bound reads 6.68: the lever form charges the short sub-span its knot span's whole `sup|C′|`, in a channel the carrier there barely moves along. The median is 1.43 and the 99th percentile 8.1.

## What a fix owes

The chart-map form per chart kind in `Interval`, taken per axis with the
lever form, and a row that pins an image where it is the smaller.

## Merged from `a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach` (2026-12-24)

On a circle passing a pole at distance `d` the whole-speed bound stands about `x/d` above the true rate a parameter distance `x` away.

- On the tilted pair (`chords::tests::tilted_pair`) the schedule's leaves read count over floor at 20 to 800.
- The least partition under the bound grows by 64 to 68 chords a decade of `d` at δ 1e-2 (`near_a_pole_the_count_grows_as_the_log_of_the_distance`), where the true turn asks 50 to 60 at any `d`.
- At δ 1e-4 the schedule carries 3,828 chords (d 1e-5) and 4,557 (d 1e-6) where a tight bound asks about 300.

The cost is chords, not soundness, and nothing refuses for it.

The tight bound: `|u′| = |(C − c)⊥ × C′| / ρ²`, an upper bound on the across-axis moment over a lower bound on `ρ²`. For a circle the moment is a closed-form trigonometric polynomial in `t`, so its sup over a piece reads as a harmonic's does.

2026-12-24 (tracker clean-up): P2, the absorbed row's band.
