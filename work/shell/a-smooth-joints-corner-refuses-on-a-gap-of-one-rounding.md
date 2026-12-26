---
id: a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding
kind: issue
title: The axial corner solve refuses where a rim runs smoothly into its neighbour and rounding leaves the moved pair a gap of one unit in the last place
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by DEMOS, from the tour's Klein bottle (`demos/tour/src/klein.rs`).

The bulb of the bottle is one solid of revolution whose wide rim is a
torus tangent to a cylinder on one side and to a cone on the other, and
whose neck is rounded by a second torus tangent to both its neighbours.
`topo::shell` of it at a wall of 0.05 refuses at ε 1e-9, sealed or opened
at either end or at both:

    Escalated { margin 4.615095305475857e-9, Band { zero: 1e-9,
      escalate: 1e-8 }, predicate: "topo::OffsetAxialRead::Corner" }

## Where it comes from

Read, not traced. `offset_axial::transversality` reads a line against a
circle as `√(r² − d²)/r`. At a smooth joint the moved pair is tangent, so
`r² − d²` is zero but for its rounding, and its root is some 1e-8: one
unit in the last place at `r = 0.775` gives `√(1.1e-16)/0.775 = 1.4e-8`,
which an arm of 0.3 brings to 4e-9. `solve_pairs` answers the tangent foot
where that reading is Zero, and keeps the refusal where it is in the band.
So a smooth joint hollows or not by how its rounding falls.
