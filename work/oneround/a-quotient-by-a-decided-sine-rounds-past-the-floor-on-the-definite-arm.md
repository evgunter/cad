---
id: a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm
kind: issue
title: "A quotient by a decided sine rounds past the admission floor on its definite arm: the census's crossing gap and reaches are off by up to u·|e|·L_min/(Kε), so they stay charged"
status: closed
opened: 2026-12-18
priority: P2
cost: M
design: true
parent: site-rounding-charges-owed-a-re-posing
closed: 2026-12-26
branch: oneround/crossing-lines-gap
pr: 11767
---

Found by the span-projection unit (U9 of the re-posing census). U5
(`a-vanishing-sine-is-posed-at-the-band-before-any-division`) handed
these two sites to U9, and the census called their rows "unsure". They
are not re-posed: they stay charged as on main.

## The sites

`crates/topo/src/census.rs` `ee_lines_closest` reads where two edge
lines come closest, once `parallel_reading` has decided the lines'
sine `s = |da × db|` past the band, levered at the shorter span:
`pm_census_ee_parallel` decides `s·L_min` against `Kε`, so the
definite arm holds `s > Kε/L_min`. Two quotients by `s` follow:

- `gap_from_ends`: the lines' gap `|e·n|/s`, with `n = da × db` and `e`
  the vector between an end of each edge;
- `reach_from_end`: each end's reach to the closest point, `e·w` with
  `w = d_y × n/|n|²`.

Each is charged `geom_core::rounding_charge` over `s`, behind a
`bare-rounding: re-pose` marker.

## The bound

`n` is off by about `u` in any direction whatever `s` is, so the gap
is off by about `u·|e|/s` and a reach by about `u·(|e| + gap/s)/s`. On
the definite arm `s > Kε/L_min`, so

    u·|e|/s ≤ u·|e|·L_min/(Kε).

For 1 m edges (`|e|`, `L_min` ≈ 1 m) at ε = 1e-12, K = 10, that is about
`1.1e-16/1e-11` ≈ 1e-5 m. Main's admission floor `16·u·box` is about
1.8e-12 m, and PR 9580's `32·u·D` is about 1.2e-11 m. Neither holds it.

The bound is analytic, a first-order worst case, and unmeasured: no
row draws crossings at the definite arm's edge and reads the quotient
against an exact or an `Interval` value, so how close real draws come
to it is not known.

## Why "past the pose, read exact" is unsound here

The re-posing rule reads a value decided on its definite arm as exact
at `f64`, because a short chain's rounding then fits the floor. A
quotient by the decided sine is no short chain. The pose bounds `s`
from below only by `Kε/L_min`, so the quotient amplifies `n`'s absolute
rounding by up to `L_min/(Kε)`, and nothing on the definite arm brings
that back under the floor. No rewriting of the formula fixes it either.
Near parallel, the place two lines come closest moves by about
`δθ·|e|/s` when a direction tilts by `δθ`, so the quantity itself is
that ill-conditioned in the stored directions.

## The pole clause's reach

The rounding fits the floor only while `u·|e|/s` stays under it, that
is for `s` past about `c·u·|e|/F`. For 1 m edges against main's floor
that is about 2e-4 rad (`c` the few units of `u` that `n` and the dot
carry). Crossings shallower than about 2e-4 rad between 1 m edges are
where the pole clause's rounding reach R would have to answer.

## Options

- **(a) Keep the charge** (what main and U9 do): both sites stay
  charged behind their markers, hand-written rounding machinery that
  the PR 8299 ruling otherwise retires.
- **(b) Read the chain at `Interval`**: lift the stored `f64` inputs
  and read `n`, `s`, `w`, the gap and the reaches as enclosures.
  `ee_lines_closest` is generic in `T: Real`. The lift
  (`Interval::from_certified`) needs `T: CertifiedBounds` on it and on
  every caller (`crossing_reading`, the ray's `line_passes`) and every
  census instantiation: a per-scalar door, which is a design addition.
- **(c) Pose the shallow crossing at the pole clause**: decide `s`
  against the reach R above and read crossings shallower than it as
  undecided. That refuses shallow crossings of ordinary edges, which
  people write naturally.
- **(d) Read end-to-line distances instead of the quotient**: each
  edge's ends against the other's line, a distance with no division by
  `s`, which a short chain reads under the floor. Where they bound the
  crossing gap and the reaches well enough for the census's question is
  not weighed here.

## 2026-12-25: option (d) is built for two edges; a ray's edge pass is left

`censusread/small-sine`: `crossing_reading` reads two edges by their ends'
distances from each other's lines (`crossing_run`). The one
quotient left there places a foot along an edge, and the distance read at it
moves by the rounding and not by the rounding over the sine (`nearest_to_line`). `ee_lines_closest`, with both charges, is left to the ray's
edge pass alone (`line_passes`, for `solid_contain::edge_meets`).

**Measured of the ray's reading**, at `f64`: a ray's span and an edge down to
three bands of tilt over it, both of the edge's ends past the band's escalation
from the ray by exact arithmetic (an end nearer than that is marked by its own
vertex's reading), about 31,000 pairs a line. None was read met, past or beyond
against the exact answer. The gap was unplaced, an escalation, on:

| ε | the ray's span | unplaced |
|---|---|---|
| 1e-6 | 2 m | 0 |
| 1e-9 | 2 m | 85 |
| 1e-9 | 1800 m, the edge 0 to 900 m along | 8589 |
| 1e-12 | 2 m | 16221 |

So what is left here is the ray's refusals, and its charge. The same
distances would answer it.

## Closed

The ray's edge pass (`census::RayPass`) reads option (d). Whether the lines
come closest ahead of the ray's start and inside the edge is read as how far
the start stands off the edge's line and each end off the ray's, across the
common normal, which is the advance times the sine: a distance, and with no
charge. The normal is `UnitVec3::cross`'s. The advance, still a quotient by the
sine, is kept as a place alone. The family row `ray_pass` holds all four lengths
against exact arithmetic at every angle, at most 7 u·D of 32.
