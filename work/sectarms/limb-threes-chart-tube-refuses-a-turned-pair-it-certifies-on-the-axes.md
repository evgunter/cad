---
id: limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes
kind: issue
title: Limb 3's chart tube refuses a spline × implicit pair turned off the axes that it certifies on them
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-24
branch: sectarms/side-end-one-ladder
---

Filed by the tangent-end unit (`sectarms/nurbs-cone-arm-3`).

## What happens

DESIGN `[tolerance.residuals]`: "Whatever a certificate or a meter reads is
a function of the geometry, so a rigid map moves it only by its rounding
width." Limb 3's chart tube breaks it. A pair at rest on the axes certifies,
and the same pair turned refuses `ssi_tube_transversality_straddle`, its
margin an enclosure tens of times wider than the geometry's.

Measured 2026-12-23 on main `721b9993d2`. The pair is a quarter of a
rim of radius 0.225 m about `z`, a partner through it, and a biquadratic ×
linear spline wall 0.3 m tall on it, its far row off the partner's
meridian by 2, 3 and 4 cm along the rim (or 0.13 of those). **None has a
tangency.** The turns are 0.7 about (1, 2, 3), 1.9 about (−2, 1, 0.5), 2.8
about (0.3, −1, −2) and 0.6 about `z`, the rim's own axis.

| ε | far row | partner | on the axes | turned, refused of 4 |
|---|---|---|---|---|
| 1e-6 | 2, 3, 4 cm | cylinder | certifies | 3 |
| 1e-6 | 2, 3, 4 cm | sphere | certifies | 4 |
| 1e-6 | × 0.13 | cylinder | certifies | 3 |
| 1e-6 | × 0.13 | sphere | refuses | 4 |
| 1e-9 | 2, 3, 4 cm | cylinder, sphere | certifies | 0 |
| 1e-9 | × 0.13 | cylinder | certifies | 3 |
| 1e-9 | × 0.13 | sphere | refuses | 4 |

The one turn the cylinder survives is the one about its own axis. The
smallest pair: the cylinder, 2, 3, 4 cm, 1e-6, turned 0.7 about (1, 2, 3):
margin `[-0.0160, 0.0692]`, where the sine along the rim lies in
[0.066, 0.13]. The sphere at the shallow wall refuses on the axes too, so
that part is a window too coarse there, and not the turn alone.

`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`
(`leaning`, `read`) builds these pairs, and a cone's beside them.

## Why

The tube reads the partner's `∇φ` from per-coordinate boxes of the wall's
point and tangents. On the axes a cylinder's or sphere's row boxes narrowly;
turned, the box of the same row holds points off it.

## What would close it

PR 9826 boxes the wall in a frame drawn from the pair's geometry. Its
lane ran these pairs on its head `3b8cb7651` at six poses each: the
cylinder at both far rows, and the sphere at 2, 3, 4 cm, certify in all
six at 1e-6, 1e-9 and 1e-12; the shallow sphere certifies in all six at
1e-9 and 1e-12. Once it lands this row holds what is left:

- **the cone**, which that branch does not have, at the same poses;
- **the sphere at × 0.13 and 1e-6**, which refuses in all six poses, on
  the axes too: a window too coarse there, not the turn;
- **the tangent rims** of `rim_rows`, turned. Its row
  `a_turned_pairs_end_reads_the_same_step` holds the end's reading alone.

## Closed

Measured again on main `09ecd387c2`, which has PR 9826 and PR 10186. No pair
certifies on the axes and refuses turned.

**Bare pairs.** Each partner at rest and at the four turns above, with the
far row off the meridian by 2, 3, 4 cm, by 0.13 of those, by 0, 3, 6 cm
(tangent at the rim's start) and by 6, 3, 0 cm (tangent at its end). Of 20
readings each:

| partner | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| plane, cylinder, sphere, cone | 20 each | 20 each | 20 each |
| torus | 5 | 15 | 20 |

The torus gives one answer in all five poses at every slope and ε, so what
it refuses is not the turn. It refuses at the looser ε only: at 1e-6 it
certifies the 2, 3, 4 cm wall alone, at 1e-9 it refuses the wall tangent at
the start alone, and at 1.37e-12 it certifies every one.

**Whole bodies.** 112 unions of a lofted wall with a partner build at 1e-6
and at 1e-9. At 1.37e-12 the first 100 of them were run, and build.

What is left of the torus is in
[a-post-touching-a-round-over-at-one-point-refuses](a-post-touching-a-round-over-at-one-point-refuses.md).
The tangent rims that refuse slowly at 1e-12 keep their own item
(`turned-rims-tangent-at-their-end-refuse-slowly-at-1e-12.md`).
