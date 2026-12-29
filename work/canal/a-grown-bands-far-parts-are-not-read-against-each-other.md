---
id: a-grown-bands-far-parts-are-not-read-against-each-other
kind: issue
title: Nothing reads whether one band about a general spine runs into a far part of itself
status: closed
opened: 2026-12-24
closed: 2026-12-29
priority: P1
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
branch: canal/far-parts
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

It cannot happen where each support is a plane, or a cylinder, a cone or a
sphere with the ball inside it. Their distances are concave there, so half
way between the two centres each would be at least `ρ`, and on the short arc
between the contacts one of the two is less.

Nor at the witness of a hole straight across a shaft, though the ball is
outside the hole. Along the hole's axis every ball of one mouth has its
contacts on the same side of its centre, and at `p` the two balls would lean
opposite ways along it.

**No proof covers the pipe tee**, whose ball is outside both pipes. The
review of PR 10488 looked for a counterexample over about 6,000 closed edges
of a ball outside a cylinder, and found none while the band did not fold.

## Done when

The pairs of a growth's cells that hold one radius are read for it, and
both witnesses pass, or it is shown for every pair of supports that the
growth's own readings exclude it.

## Settled

A fillet's band along a closed edge is shown to keep clear of itself, or is
told undecided (`crates/geom-brep/src/growth/apart.rs`). The pipe tee needs no
reading: over any two convex supports with the ball outside, two balls that
touched so would leave the supports no edge. A chamfer's band can meet itself
(`a-grown-chamfers-far-feet-can-meet`), and an open edge's is not read
(`an-open-bands-far-parts-are-not-read-against-each-other`).
