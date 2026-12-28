---
id: a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding
kind: issue
title: The axial corner solve refuses where a rim runs smoothly into its neighbour and rounding leaves the moved pair a gap of one unit in the last place
status: closed
opened: 2026-12-26
closed: 2026-12-28
priority: P0
cost: M
pr: 12076
refs: [offset-axial-meters-a-tangent-planes-separation-whose-rounding-grows-like-a-root]
branch: shell/smooth-joint-corner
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

`offset-axial-meters-a-tangent-planes-separation-whose-rounding-grows-like-a-root`
is about the same root of a rounding, in a wall's separation from a
tangent plane.

## Reproduction

`the_solid_bulb_does_not_shell` in `demos/tour/tests/klein.rs` pins the
refusal: the solid that the bulb's outside bounds, `shell_open` at 0.05 m
with nothing opened, with either end, and with both. The outline is a
tangent `arc_to` from the bore into the wide rim, and a tangent line from
there up the flare.

## Whether a user can get past it

Not by a dimension that could be named beforehand. Measured on that solid
in the debug profile at ε 1e-9, with nothing opened (the rim is its radius
at the middle of the wall, in metres):

| flare | rim | |
|---|---|---|
| `FRAC_PI_6` (the bottle) | 0.80 | refuses, 4.6e-9 |
| `30_f64.to_radians()`, one unit in the last place less | 0.80 | hollows |
| 30° | 0.75, 0.79, 0.81 | refuses, 4.6e-9 |
| 30° | 0.85 | hollows |
| 29°, 31°, 45° | 0.80 | refuses, 4.5e-9, 4.8e-9, 6.8e-9 |
| 24° | 0.80, 0.85 | hollows |
| 26° | 0.75 | refuses, 4.0e-9 |
| 34° | 1.00 | refuses, 5.2e-9 |

Moving the flare or the wide rim's radius rolls the rounding again, and
most cells tried here refuse.

## Its band

P0, raised from P2 by SHELL on 2026-12-26: a body turned from a profile
with smooth joints is ordinary, shell is a normal verb, and whether it
answers turns on how one rounding falls. No dimension that a user could
name gets past it.

## Traced, and closed

2026-12-28. The reading above is right for an arc into a line, and it was
half of the cause. Traced over random turned bodies whose arcs run smoothly
into their neighbours:

- **An arc into a line** is this row's root of a rounding. At `ε = 10⁻⁹` it
  falls in the band and escalates. At `ε = 1.37·10⁻¹²` it reads as a
  crossing, the corner is placed at a root that is rounding, and the edge
  there does not certify (`DescriptionUncertified`). At `10⁻⁶` it falls
  inside the zero and the body builds.
- **An arc into an arc** refused at every `ε`, for another reason: the
  corner solve has no pair of two circles.

Both corners are now the old corner carried by the two moves
(`offset_axial::carried_corner`), and what is decided is how far the corner's
image under one move stands from the other surface: a length, whose rounding
is that of the radii. The counts are in the pull request. The rows are
`shell_smooth_joints` (`sweep`), `a_smooth_joint_read_back_shells`
(`step-import`) and `the_solid_bulb_shells_to_the_drawn_wall` (the tour).
