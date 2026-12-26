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

## Any body with a face or an edge through the touch (2026-12-26)

Measured on the same block with a bore of radius 1, `f64`, the default ε, for an
extruded and a revolved bore, on main at `044d73ec75` and with BORDERS' cure of the
carried pinch's names (`6f55b78b4a`). The half that the split pinches refuses with
this same undecided corner (margins 0.50 to 1.75) against each of these blocks, as a
union in both orders, an intersect, and a subtract with one tool or two:

- a floor under the whole bottom;
- a peg under the bottom, one corner of it at the touch;
- a block with a side through the touch, standing in the bottom's plane, and the
  same block running on through it.

A block that holds the touch inside, or is clear of it, builds. So does the pinched
body that a `Subtract` or an `Intersect` with a block makes in place of the split.

Two more refusals at the same vertex, run on `6f55b78b4a` only and not traced:

- A second `Split`, by the upright plane through the touch and the axis:
  `Split(Reduce(SliverSector))`, with the reading undecided at margin 1.272.
- A `Shell` of 0.05 with nothing open: `CornerSection`, `Graze { sine: -5.3e-17 }`.

The scenes are `probe_half` and `probe_downstream` in
`crates/editor-core/tests/a_carried_pinch_keeps_its_names.rs` on the branch
`reads/carried-pinch`, which print what they find and are not for main.

## Done

When the union gives the bored block back, or refuses by a reason that a user
can act on.
