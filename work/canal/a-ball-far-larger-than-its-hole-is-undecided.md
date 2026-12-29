---
id: a-ball-far-larger-than-its-hole-is-undecided
kind: issue
title: A fillet whose ball is some thirty times larger than the hole it runs round is undecided, since the room before its band folds is read at every size
status: open
opened: 2026-12-29
priority: P3
cost: M
refs: [a-grown-bands-far-parts-are-not-read-against-each-other, a-slanted-holes-growth-is-mostly-undecided]
---

`room` (`crates/geom-brep/src/growth/apart.rs`) shows that a closed edge's band
folds at no size on the way, and gives up after 60,000 cuts. Round a hole of
radius `R` a ball of radius `r` leaves about `R/(R + r)` of its size before the
fold, over the whole rim and over most of the sizes, so the cuts go up as that
goes down.

Measured on `canal/far-parts` at 1e-9, by the growth alone, with the largest
ball that the growth itself takes there:

| Hole | Largest ball | Shown to |
|---|---|---|
| 0.01 in a shaft of 10 | 1.15 | 0.277 |
| 0.001 in a shaft of 10 | 0.56 | 0.029 |
| 0.1 in a ball of 10 | 4.94 | 4.16 |
| 0.01 in a ball of 10 | 4.97 | 2.83 |
| 0.001 in a ball of 10 | 4.93 | 1.53 |
| 0.01 in a plate, square | 38.4 | 31.4 |
| 0.001 in a plate, square | 33.6 | 12.1 |

A hole of 0.1 in a shaft of 10 or in a plate is taken to the largest ball, and
so were all the other poses of the review's table: tees and rods beside each
other, rings, countersinks, tapered and leaning holes.

Before the reading, main took the poses in the shaft and in the ball, at half
and at nine tenths of the largest ball. In the plates it did not: it could not
tell whether those bands fold (`Growth::fold` below nothing at its least).

`by_station` chooses which range is cut by the first order, and cutting the
wider range or trying both did no better. Not tried: with
`|κ|² = h_b² + ((h_a − cos·h_b)/sin)²`, to keep the exact bound of the hole's
kind for `h_b` and to read the second term alone to first order.

## Done when

The poses of the table are taken to 99 % of the largest ball.
