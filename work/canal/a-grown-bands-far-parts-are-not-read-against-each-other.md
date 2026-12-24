---
id: a-grown-bands-far-parts-are-not-read-against-each-other
kind: issue
title: Nothing reads whether one band about a general spine runs into a far part of itself
status: open
opened: 2026-12-24
priority: P2
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
---

`Growth::fold` (`crates/geom-brep/src/growth.rs`) says that a band does
not fold beside any one station, and the reach (`grown_reach`,
`crates/sweep/src/blend/reach/grown.rs`) reads it against other faces and
other bands. Neither says that two stations far apart along one edge have
their regions apart. No body is known where they are not.

## What is known

Let the regions of two stations first touch at the radius `ρ`, at a point
`p`. Off the supports, both arcs are there square to one line, and on
opposite sides of it, so the two balls touch at `p` and their centres are
exactly `2ρ` apart. (On a support, `p` would be the contact of both, and
the centres one.) So there is nothing to read where no two centres of one
radius are `2ρ` apart along a direction that lies in both arcs' cones.

It cannot happen where each support is a plane, or a cylinder or a sphere
with the ball inside it. Their distances are concave there, so half way
between the two centres each would be at least `ρ`, and on the short arc
between the contacts one of the two is less. Neither witness is covered by
this: the shaft's hole and both pipes of the tee have the ball outside.

## Done when

The pairs of a growth's cells that hold one radius are read for it, and
both witnesses pass, or it is shown for every pair of supports that the
growth's own readings exclude it.
