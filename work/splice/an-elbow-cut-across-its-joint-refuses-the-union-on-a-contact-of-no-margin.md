---
id: an-elbow-cut-across-its-joint-refuses-the-union-on-a-contact-of-no-margin
kind: issue
title: An elbow notched across its pipe's joint refuses the union with the piece: whether a recorded contact holds along its witness has no margin
status: dispatched
opened: 2026-12-26
priority: P0
cost: M
branch: splice/elbow-joint
---

Found by the STEP round-trip survey (2026-12-26). Measured on main with PR
11639, which lets a pipe's joint be split.

## What

An elbow (a circle of radius 0.25 swept along a line of 1 and then round a ring
of radius 1 through 1 rad) is cut by a brick that takes one side of it (y > 0.1,
x > 0.1 or x < -0.1) over 0.8 < z < 1.2, across the joint of its cylinder and
its torus. Both parts build and are valid. **Their union refuses** at ε 1e-6,
1e-9 and 1.37e-12:

    Escalated { decision: Coincidence(Contact, Moot),
                predicate: ContactVerifyRead::SecondOrd…, margin: 0 }

A margin of zero is an exact tie that the reading takes for undecided. The
cylinder and the torus touch along the joint's circle, and their curvatures
along it differ in one direction only, so a second-order reading along the
circle itself is zero by construction. That is where I would look first; it is
not traced.

The brick that takes the elbow's whole width there refuses otherwise,
`CurvedPierceUnsupported`: an edge of one part touches or crosses a face of the
other.

A notch in the elbow away from the joint stops where a plain bar's does
(`a-round-bar-notched-part-way-does-not-unite-with-its-notch`), and one in a
bend alone at the spiric and spline edges that a plane cuts in a torus.

## Done when

The elbow unites with its piece in both orders at the three ε.

## Native, and on main (2026-12-26)

No STEP is involved: `sweep::path_sweep` makes the elbow. On main without PR
11639 (`8616bfd98a1`, ε 1e-9) the brick with y > 0.1 cuts the elbow, and the
union refuses as above in both operand orders. The bricks with x > 0.1 and
x < -0.1 don't cut it there: the joint's split refuses, which PR 11639 cures.
`path_sweep` is younger than main of 5 December, so there is no older state to
compare with, short of an elbow made another way, which was not tried.

## Traced (2026-12-29): two causes, and the guess above is wrong

**The contact of no margin is the glue door's**, and `κ_rel` is not zero all
along the joint. It is `cos φ / (R + r cos φ)` there, zero at two points. The
pair is the cylinder of one part and the torus of the other. They end on the
joint's circle and share only the points where the cut crosses it, or none of
it. The door (`boolean::verify_distinct`) glues no junction there, since the
joint is no convex crease of either part, and so it read the tangency table
round the whole circle, both zeros included. A turned elbow refused the same
reading as `TangencyUnsupported`.

It is mended: two faces that share only points of a circle that their surfaces
run on smoothly across, and leave it on opposite sides, are a `Junction`
whatever their edges there are, and two that share nothing of it are not glued
(`crates/topo/README.md`, C4). `an_elbow_unites_with_what_is_cut_from_it`
(`crates/sweep/tests`) holds it for cuts that leave only circles in the bend, a
lengthwise one and a notch whose far end lies in a plane through the bend's
axis, in both orders at the three ε. The full-width notch of that kind united
before.

**What is left is a plane's cut of the bend.** Every brick in "What" above ends
in a plane across the bend, whose section is a `Spiric` edge. It lies on the
torus that its face is glued one carrier with, and where it meets that face's
boundary has no reading (`carrier_cross::boundary_crossing`, `Unread`), so the
union refuses `CurvedPierceUnsupported`, and in some poses
`EdgeCarrierUnsupported { PlanarCrossing }`. It is behind the first cause on
every brick, and alone on the one that takes the whole width. The cut at
`x = 0.5` of `a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face`
stops at the same place, and `splice/torus-halves` has it.

One part less the other, and the two's common part, still refuse
(`FallbackExtentUnsupported`): the section of a cylinder and a torus tangent
along a meridian is not listed (PR 11498).

**The bricks with that mend beside this one** (2026-12-29: `splice/torus-halves` at
`763dae30dda` and PR 12142 in one tree, elbow 0.25 on 1, both orders, the same at the three ε):

| the brick takes | the union |
|---|---|
| the full width | the elbow, at its closed-form volume. A second cut of it refuses `EdgeCarrierUnsupported { PlanarCrossing }` |
| y > 0.1 | refuses `EdgeCarrierUnsupported { PlanarCrossing }`, a spiric edge against a plane face |
| x > 0.1, x < -0.1 | refuses `JunctionEndUnread { NearBoundary }` |

The last is a third cause, and nobody has it. By reading and not traced: an edge that
ends on the junction's rim is shown to leave on its own side by a bound on its speed
and a distance off the rim (`reduce::leaves_on_its_side`,
`carrier_touch::arc_clear_of_ball`), and a spiric edge has neither
(`carrier_speed::speed_hi` answers `None` for one).
