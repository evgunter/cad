---
id: a-fit-whose-rims-coincide-along-a-curve-is-never-quietable
kind: issue
title: a fit whose rims coincide along a curve is never quietable: a run along a curve is placed on no overlap
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Named as a limit by PR 10818, and asked for by its review.

`topo::ContactPlaces::of` places a touch between two parts by points that
answer for all of it. A run along a line has one, its middle, where the
faces along it are planes, cylinders or cones. A run along a curve
(`EdgeEdgeOverlap` of two curved edges, as where two rims are one circle)
has none, so `localize` (`crates/editor-core/src/checks/at_rest.rs`) takes
it for a touch that no overlap holds, and the finding carries no pair,
however well a `Gap` states the fit.

The fixture is "rims coincide" of
`intent_s5_c_quietable::a_disc_sunk_in_a_chamfered_top_is_loud_today`: a
disc sunk 0.1 into the top of a tube whose chamfer starts at 0.9, so that
the disc's lower rim and the chamfer's are one circle. Placing the run
will not quiet it alone. With the rims apart the same bodies are loud too,
for `an-undecided-pair-off-the-overlap-keeps-a-fit-loud` (P1), which has
to land as well.

About a circle on planes, spheres, and the cylinders and cones coaxial
with it, the faces keep one angle to the circle's plane all the way round,
so one point would answer there too. A torus's oblique circle, and any
other curve, would need its own argument.

P2: loud and unquietable, never wrong, and it takes two rims of one circle.
