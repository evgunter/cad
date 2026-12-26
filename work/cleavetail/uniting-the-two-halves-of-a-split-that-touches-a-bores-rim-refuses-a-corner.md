---
id: uniting-the-two-halves-of-a-split-that-touches-a-bores-rim-refuses-a-corner
kind: issue
title: The two halves of a split that touches a bore's rim do not unite again: whether a corner is straight is undecided
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Witness

A block x and y from -2 to 2, z from 0 to 1, less a cylinder of radius 0.5
about the z axis. A `Split` by the plane that holds the bottom rim's tangent at
azimuth 0.4 and leans off the wall's tangent plane by 0.3, into the bore. A
`Union` of the two halves refuses, for an extruded bore and for a revolved one,
through Python at `f64`, ε 1e-9 and 1e-6:

> the Boolean op refused: whether a corner is straight or folds back on itself
> is undecided: margin 1.144262316783011e0 lies past the ambiguity band
> (1e-9, 1e-8), a decided sign this decision cannot use

At azimuth 0, the rim's own vertex, a document refused it before the split's
crossings there had names. The kernel was not traced. At the touch two edges of
the split's section leave one vertex along one tangent, which is where a corner
could fold back.

## Done

When the union gives the bored block back, or refuses by a reason that a user
can act on.
