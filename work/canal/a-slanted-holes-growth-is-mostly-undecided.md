---
id: a-slanted-holes-growth-is-mostly-undecided
kind: issue
title: A sound blend near its stop is often not judged by its growth, and one on a slanted hole or cut well before it
status: open
opened: 2026-12-24
---


`geom_brep::growth` can end *undecided* on a blend that does grow. It
answers `GrowthRefusal::Undecided` with the size that is proved, and the
blend battery words that as a limit of the reading
(`UngrownWhy::Undecided`). None of the poses below was decided wrongly.
They are from two reviews of PR 10456, in millimetres, asked at 1e-9 where
no tolerance is named.

**How near to its stop a blend has to be.** In the first review 22 poses,
crossings of a plane, a cylinder, a cone, a sphere and a torus that lean up
to 50 degrees, were asked short of their proved stop by a share of it:

| short of the stop | undecided at 1e-9 | at 1.37e-12 | at 1e-6, of 16 |
|---|---|---|---|
| 3e-2 and 1e-2 | 0 | 0 | 0 |
| 3e-3 | 0 | 0 | 6 |
| 1e-3 | 3 | 3 | 10 |
| 3e-4 | 5 | 5 | 10 |
| 1e-4 | 10 | 12 | 10 |

The second asked 0.1 to 1 % short: 5 of 12 flats and 4 of 33 balls were
undecided.

**Where it is farther off:**

| family | pose | stop | proved to |
|---|---|---|---|
| a ball at a slanted hole, shaft 10, hole 3 | 45 degrees from square | 3.5 | 3.458 |
| | 50 degrees | 3.5 | 3.341 |
| | 55 degrees | 3.5 | 3.10 |
| the same, off the axis | shaft 10, hole 3.53, 0.347 off, 44.6 degrees | 3.0615 | 3.011 |
| | shaft 2.942, hole 0.751, 1.032 off, 54.6 degrees | 0.5799 | 0.4376 |
| a ball in a rod of radius 2 cut aslant by a plane | 30 degrees or less | 2 | every size asked, to 1.996 |
| | 45 degrees | 2 | 1.984 |
| | 50 degrees | 2 | 1.952 |
| | 60 degrees | 2 | 1.72 to 1.76 |
| | 70 degrees | 2 | 1.09 to 1.19 |
| a flat | square tee, shaft 8.195, branch 0.162 of it, at 1e-6 | 16.39 | 15.99 |
| | square hole, shaft 10.317, hole 0.252 of it, open over 0.678 to 0.967 rad | 20.62 | 20.26 |
| | cylinder 4.558, a plane whose normal is 60 degrees off its axis | 9.101 | 8.739 |
| an arc that ends beside the rim's thin place | cylinders 10.19 and 7.13, ends 0.036 past it: 0.744 and 0.992 grow | | 0.703 |
| an arc that holds the thin place | an end 0.16 from it | 0.3745 | under 0.31, undecided there |

In a sample of 80 holes and branches slanted by up to 77 degrees and off the
shaft's axis, 15 were undecided, most of them past 60 degrees.

The rim of such a hole is long and turns sharply at its two far ends, where
the ball's path turns more sharply still, so its cells are narrow there.
That is the likely cause for the slanted ones, and it is not measured apart
from the angle. Nobody has looked for the arcs' cause.

## Done when

A hole or a cut slanted by up to 75 degrees is judged at the sizes that a
part has, and so is an arc that ends beside a thin place; or what stops them
is measured and stated.
