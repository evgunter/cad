---
id: a-cones-parallel-and-a-spheres-small-circle-read-an-edge-off-its-surface-without-its-stand
kind: issue
title: A cone's parallel leg and a sphere's small-circle leg read an edge across a plane that is not square to the surface, with no term for how far the edge stands off it
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10170
priority: P0
cost: M
branch: embed/leg-by-the-cones-parallel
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

**The mend.** An edge is read across a surface square to the face along
the leg (`SurfaceCurve::square`), as a torus's parallel reads a spline's. A point off the face has its
foot down the face's normal, so an edge meets such a surface where its foot
meets the leg.

- It is the sphere about the axis through the leg, whose radius is the
  leg's over the normals' climb along the axis. On a cone that is the
  sphere about the cone's apex, at every half-angle. At `m` off it leaves
  the normals by `m²/2P`, `P` its radius.
- Where the normals climb out of the leg's plane by less than one in 8 (a
  slender cone, a circle near a great one) that sphere
  is large and the plane stands for them. It leaves up to `m/8`, and the
  meeting's reach holds that share of the root's own offset from the leg
  (`Square::reach`), so a station nearer the foot reads a straddle and
  no side. The band alone does not settle it: an edge that stands `0.999`
  of the tolerance off is past the band from a station a few hundredths of
  it from the foot.
- That plane is sound while an eighth of the edge's stand is under the
  band's top: past it the plane can miss an edge whose foot meets the leg,
  and no meeting carries the reach (`LEVEL`'s docs). Tier 3 and the point
  doors' bands hold it with room.
- A torus's and a sheet's parallels take the same two surfaces.
- The cone of the normals is not used. Its two nappes merge where the
  leg's plane nears the normals, and at `Interval` a circle's crossing of
  it reads nothing on half the small circles past 45°.
- A cone's sphere cuts the cone in the leg's mirror on the other nappe too,
  and which one a crossing is on is decided along the axis
  (`Section::Nappe`). Within the band over `cos a` of the apex that is in
  band, and a parallel leg there gives no reading; a ruling does.

The side at a crossing is read from the face's normal, which is the square
surface's tangent there, and an edge that lies in the square surface, or
comes near it at its end, is told from the face's other curves on that
surface's own section and not the plane's.

**What it leaves.** At a tolerance of `1e-12` a small-circle leg of
angular radius 0.005 across a rim about 1 m wide reads nothing on half its
paths: the residual against a sphere that small is rounding over the band.
The door reads a great circle first, and places every station.

A spline crossing's lever holds the sphere's radius, at most 8 of the
leg's, and past the session box of 1e3 m it is refused. Read on faces whose
parallels are 20 m and 200 m in radius and more, band (0.5e-9, 1e-9): on a
sphere no path and no station is lost, and on a cone none beside a circle
or an ellipse. Beside a spline on a cone of 200 m, its edges 200 to 900 m
from the apex, few stations read at all, and fewer than across the plane:
at 45°, 70° and 80° together 40 of 712 before and 15 now. No station is
lost at 20 m.
