---
id: a-body-releases-by-the-outline-of-its-shadows
kind: unit
title: topo::releases_along decides every body whose shadows are bounded, by whether two of them overlap
status: open
opened: 2026-12-26
priority: P1
cost: H
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` (`crates/topo/src/release.rs`) proves a release by
parting the shadows of each two faces that lean one way (a strip between
them, a ring round one, or the rim of the convex hull of one), and refutes
one by any two faces that a line leaves and enters by. What is left is
`Release::NotDecided`. In `a_body_releases_along_a_pull.rs`
(`crates/sweep/tests/`) those are:

- **A round part with both its ends rounded, along its axis**: a knob, a
  washer or a handle with a fillet at each end. Each fillet is a torus
  about the pull, one leaning each way, and a torus that leans by more than
  ε proves nothing. With one end rounded the other end proves it. A ring
  along its axis is the same.
- **A step whose outline is not convex, on both sides of a plate**: a boss
  or a rib in the shape of an L. No strip, ring or rim parts the end of
  the boss from the face round it. One that is convex and of straight sides
  and arcs of circles is parted by its rim.
- **A step along an ellipse or a spline.** It is parted as straight sides
  are, each edge against one direction, so its bulge counts whole.
- **The wall of a round hole that leans by more than ε, beside the face
  that it opens**: a plate with a round hole, pulled askew. The wall's
  shadow is inside the hole's edge and the face's outside, and the hull of
  neither says so.
- **A round face that turns over beside another**: curved walls that run
  into each other, pulled across. The outline of its shadow is no edge.
- **A groove filled by another solid.** The two shadows overlap, and no
  line is doubled.
- **Walls that lean within ε**, whose bounds add up past it though no line
  is that far off: ten slots, or one round hole that leans by 0.3ε.

It is P1 by its first two: both are ordinary moulded parts, and of the
drawn parts that release about one in six is left undecided.

## Owed

1. **A torus about the pull, parted like any convex surface.** A line along
   the torus's own axis meets it at `±√(r² − (ρ − R)²)`, so it enters at
   most once. Where the axis is off the pull by a small angle `τ`, a line
   can enter twice only near the two circles where the tube is upright,
   within a few `r·τ` of them, which two rings bound. So the face is
   parted, for a charge of that order. This is the cheap part, and decides
   the first of the five.
2. **The winding of the outline.** The edges of two shadows are read
   against each other in the plane square to the pull. The two outlines of
   a step run along one line there by construction, so touching has to
   read as apart.
3. **The outline of a face that turns over**: its silhouette, as an edge of
   its shadow. A ruled face's is a line, and a sphere's a circle. With it,
   a hull that is drawn about an edge's whole circle parts a hole's wall
   from the face that it opens.
4. A torus off its axis, whose shadow can lie on itself.
