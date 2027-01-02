---
id: a-cones-ellipse-arc-has-no-rate-in-a-duals-enclosure
kind: issue
title: A cone face has no rate in a dual's enclosure: its remainders' slopes are not bounded
status: open
opened: 2027-01-02
priority: P2
cost: H
---

A cone face reads its rims, its rulings and the junctions between its edges
to first order in how far they stand off the cone, and an ellipse arc by a
quadrature where its bound is proved and by a closed form elsewhere. Each sum
is charged what its reading leaves out (`rim`, `segment`, `ellipse_far`,
`ellipse_near`, `crates/geom-brep/src/props/cone_shape.rs`). No such
remainder's rate is bounded, and the code says so (`rests`): at `DualInterval`
the face's area and flux have the whole line for a rate in any slot where a
number of the cone, of the anchor or of an edge moves. That holds the truth and
says nothing. Before the face read its strip a rim and a ruling were read
exactly as if they stood on the cone, and only the ellipse arc had no rate.
`Dual64` is not touched, and no value is.

**Why it is not the rule's own rate.** It was, before `Real::left_out` took
what a remainder rests on, and where the closed form reads the arc that
enclosure did not hold the truth. Measured on one arc of 2.2 of its
parameter's turn, at half angles of 0.01, 0.05, 0.4, 0.8 and 1.4 and five
leans of its plane, against the quadrature of its 500 parts:

| The arc | Parameter | Rates outside |
|---|---|---|
| on its cone | the half angle, the slant or the lean, cone and section together | 0 of 120 |
| raised `1e-11` | the same | 48 of 120, by up to 6e-11 |
| raised `5e-10` | the same | 94 of 120, by up to 7.8e-8 (half angle 1.4: a rate of -4.2e-4) |
| any of the three | the cone alone or the arc alone | 64 of 80 each, by up to 32 on a rate of 15 (half angle 0.01) |

The last is not the band's: an arc that leaves its cone as a number moves has a
rate there at once, where it is off by nothing. The quadrature's own enclosures
held the truth on all 150 that it answered, its remainder being under its
rounding.

**What each wants.**

- *A rim's and a segment's* is of the second order in the edge's offsets, each
  read off the stored record, so its rate is their size times theirs.
- *The closed form's* is the arc's offset from the face's own slant, by height
  and by radius. Its rate in that offset is of order one, and in everything
  else is the offset's size. The offset is read off the stored record, so its
  tangent is there to take, as a spheroid's strip takes its own
  (`Stretch::strip_rests`).
- *The quadrature's* is truncation and the nodes' rounding, `2⁻⁵¹` of the most
  that the integrand reads in a disc. Its rate wants the most that the
  integrand's own rate reads there.

Nothing reads such a rate today (ERROR-DESIGN E7's pruning is not built).

**True when done.** `rests` bounds them all, and a row holds a cone face's rate
at `DualInterval` to the truth in every number, with its edges on the cone and
off it, and the exact one narrow.
