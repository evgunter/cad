---
id: a-cones-parallel-and-a-spheres-small-circle-read-an-edge-off-its-surface-without-its-stand
kind: issue
title: A cone's parallel leg and a sphere's small-circle leg read an edge across a plane that is not square to the surface, with no term for how far the edge stands off it
status: open
opened: 2026-12-23
---


Filed by EMBED's `embed/leg-by-the-crest` lane, as the sibling of
`work/embed/a-parallel-leg-by-the-crest-reads-a-spline-edge-off-its-torus-without-the-reach-that-costs.md`.

**What happens (by reading; no wrong answer has been looked for).** The
direction table (`direction`,
`crates/geom-brep/src/curve_pair/on_surface.rs`) reads an edge across the
leg's plane wherever that plane is transversal to the surface. An edge
point `m` off the surface has its foot down the surface's normal, so the
crossing of the plane is the foot's crossing of the leg only where the
plane holds the normals along the leg. Two legs' planes do not:

- a cone's parallel (`Family::Parallel` on a cone, `ruled_region.rs`'s
  `parallel`): the crossing stands `m·tan a / tan α` along the leg from
  the foot's, `a` the cone's half-angle and `α` the angle between edge
  and leg. At a half-angle of 80° that is `5.7m / tan α`, at 89° `57m /
  tan α`;
- a sphere's small circle about a pole (`Family::SmallCircle`,
  `sphere_region.rs`'s aimed path): `m·cot ψ / tan α`, `ψ` the circle's
  angular radius, with no bound as the circle closes on its pole.

The meeting's reach holds nothing for it, and the edge may be a circle,
an ellipse or a spline. A meridian's, a ruling's, a generator's, a great
circle's and a cylinder's parallel's planes hold the normals, and need
no term.

**Unlike the torus's crest**, the plane is transversal here, so the shift
is a bounded multiple of `m` on any one cone, and a wrong side needs a
flat cone or a small circle.

**A mend** is the torus's (`SurfaceCurve::square`): read the edge across
the cone of the surface's normals along the leg, whose apex is on the
axis (a sphere's is its centre). The curve × face table reads a circle,
an ellipse and a spline against a cone. The plane stays right where the
cone's nappes merge into it.
