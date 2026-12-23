---
id: a-cones-parallel-and-a-spheres-small-circle-read-an-edge-off-its-surface-without-its-stand
kind: issue
title: A cone's parallel leg and a sphere's small-circle leg read an edge across a plane that is not square to the surface, with no term for how far the edge stands off it
status: open
opened: 2026-12-23
priority: P0
cost: M
---


Filed by EMBED's `embed/leg-by-the-crest` lane, as the sibling of
`work/embed/a-parallel-leg-by-the-crest-reads-a-spline-edge-off-its-torus-without-the-reach-that-costs.md`.

**What happens.** The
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

**Demonstrated at the cone's door** (the probes are at `4880c78e47`, `cone_stand_probe.rs` and `sphere_stand_probe.rs`; `RuledFaceRegion::contains`, `f64`):
the strip of a cone between two plane sections tilted half way to its
rulings, each edge exactly on the cone, the face's cone moved ±0.9e-9
along its normal under them, 288 stations 1.2 to 1000 bands from an edge
along a ruling.

| half-angle, edges | band | right | wrong | undecided | farthest wrong |
|---|---|---|---|---|---|
| 80°, ellipses | (0.5e-9, 1e-9) | 238 | 50 | 0 | 5.0e-9 m |
| 80°, ellipses | (1e-9, 1e-8) | 288 | 0 | 0 | |
| 89°, ellipses | (0.5e-9, 1e-9) | 176 | 112 | 0 | 4.0e-8 m |
| 89°, ellipses | (1e-9, 1e-8) | 238 | 50 | 0 | 5.0e-8 m |
| 89°, the same on splines | (0.5e-9, 1e-9) | 269 | 11 | 8 | 3.5e-8 m |
| 89°, the same on splines | (1e-9, 1e-8) | 273 | 5 | 10 | 2.9e-8 m |

At 45° none is wrong, and none with the face not moved. A circle edge on
a cone is one of its parallels, so no parallel leg crosses it obliquely.
At 80° every parallel leg against the splines, each half a section long,
was set aside, on the cone or off it, so those rows show nothing.

**The sphere's small circle reads wrong along its path, and no door
answer was seen.** Paths aimed so that their corner stands 1.5 to 200
bands from the edge, on the unit sphere under a circle: at an angular
radius of 0.02, 200 of 560 wrong at (0.5e-9, 1e-9) and 40 of 560 at
(1e-9, 1e-8); at 0.1, 80 of 560 and none; at 0.5 none. A circle and a
spline read alike. The door reads a great circle first, whose plane holds
the normals, and placed every station right.

**A mend** is the torus's (`SurfaceCurve::square`): read the edge across
the cone of the surface's normals along the leg, whose apex is on the
axis (a sphere's is its centre). The curve × face table reads a circle,
an ellipse and a spline against a cone. The plane stays right where the
cone's nappes merge into it.
