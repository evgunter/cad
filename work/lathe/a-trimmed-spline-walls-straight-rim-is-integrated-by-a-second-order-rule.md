---
id: a-trimmed-spline-walls-straight-rim-is-integrated-by-a-second-order-rule
kind: issue
title: A trimmed spline wall's straight rims are integrated by a midpoint rule in the round's count of pieces, however long the rim, and they hold nearly all of the volume's remainder
status: closed
closed: 2026-12-25
branch: lathe/untrimmed-spans
pr: 11052
opened: 2026-12-25
priority: P1
cost: M
---

Found by LATHE's spline-repeats lane (2026-12-25), asking why a lofted
circle in one wall costs more to measure than in four.

## What

Past the exact rule's window, and on every rational chart, the trimmed
lane's outer rule (`crates/geom-brep/src/props/quad/trimmed.rs`) is a
midpoint rule, and each chord takes the round's count of pieces whatever its
length. The remainder's width over a chord of length `L` in `n` pieces goes
as `L⁴/n³`. What refines a cut wall is then its straight rims, the longest
chords and the plainest.

Measured at the last round of the measure after a rim notch, release:

| Body | Remainder | of it on the straight rims |
|---|---|---|
| `full`, main's four walls | 3.7e-7 | 3.6e-7 |
| `circ2`, main | 3.60e-6 and 3.05e-6 | all but 3e-9 |
| `full`, one wall (`lathe/loft-exact-wall`) | 3.05e-5 | 3.04e-5 |

The rim on the chart's lowest `v`, where a column has no height, took as
many pieces as any and gave exactly zero.

## Closed

- A chord on the lowest `v` is not integrated.
- Along a chord on which `v` stands still, on weights constant along `v`,
  the inner column is a function of `u` alone: on a span a polynomial over
  `w(u)³`. `OuterRule::along` forms its Bernstein row by products of the
  wall's own rows, and `props/quad/series.rs`, which holds the argument,
  integrates it by the curved rims' Taylor rule at a higher order, with its
  certified remainder. What it is wide by is the rows' rounding, at every
  degree. It is read once a face, held with the face's area across the calls
  on it, and the rounds are left with the trim's own images.
- What the reading does not settle keeps the midpoint rule, and never
  refuses for it.

What is left, on weights that move both ways:
`a-straight-rim-on-weights-that-move-both-ways-still-takes-the-second-order-rule`.
