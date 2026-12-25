---
id: a-parallel-leg-near-an-equator-is-refused-where-its-own-plane-reads-it
kind: issue
title: A torus's parallel leg gives no reading beside a spline in a window by each equator, where the leg's own plane would read it, and it costs twice the plane's reading
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10170
branch: embed/leg-by-the-cones-parallel
priority: P2
cost: M
---

Filed by EMBED's `embed/leg-by-the-crest` lane, from the review of PR
10152. No wrong side is known here: what is lost is an answer.

**What happens.** A spline edge is read against a torus's parallel leg
across a surface square to the torus along the leg
(`SurfaceCurve::square`, `crates/geom-brep/src/curve_pair/on_surface.rs`).
By an equator that is the cone of the torus's normals, and within 8 bands
of the equator (`NAPPES`) the leg's own plane. From there to about
`√band` from the equator the crossing reading cannot tell the cone's
nappes apart along an edge, so the leg gives no reading. The meridian legs
and the aimed paths place nearly every such station all the same. Across
the leg's own plane, the reading before that PR, the leg reads there.

**What is lost.** Of about 23,300 stations on random faces, 28 that the
plane's reading places are refused. Two shapes make them up:

- **A face wholly inside the window, along the equator.** Torus (6.871,
  0.2301), a quad about ±1.2e-5 rad high and 0.15 rad long, band (3e-9,
  6e-9). A station far from it at its own tube angles, such as (u, v) =
  (-1.494, -9.06e-6), is refused: both meridians meet nothing, and both
  parallels and all 96 aimed paths are in band. The plane reads "out".
- **A strip round the whole tube with edges near meridians**, the station
  1.5 bands from an edge, once 100. Torus (29.25, 8.96), v = π + 2.9e-7:
  every path is in band.

Stations in general position near an equator lose nothing: none of about
65,000, over six face shapes on four tori and both equators.

**What it costs.** Torus (2, 0.5), 16 spline edges, one placement. The box
was shared, so the figures are ratios:

| edges | square surface | the leg's plane |
|---|---|---|
| splines of 10 spans | 2.3 to 2.4 ms | 1.3 ms |
| splines of 60 spans | 10.2 to 13.7 ms | 4.7 to 4.8 ms |
| circle arcs | 0.10 ms | 0.10 ms |

Near an equator it is 3 to 5 times the plane's, since a parallel leg that
is set aside sends the walk on to the aimed paths.

**The mend to look at first** is a later hand-over from the plane to the
cone, with what the plane leaves held in the meeting's reach. The plane
leaves `m·|sin v|` of an edge `m` off the torus. The review kept the plane
while `|sin v| < 0.02·|cos v|`, with nothing in the reach (its mutant 18):
at one seed and time budget the losses went from 18 to 2 in one sweep and
from 6 to 0 in another, with none wrong, and the rows of
`crates/topo/src/crest_leg_rows.rs` stayed green. PR 10170 holds what a
cone's parallel's plane leaves in the reach (`SurfaceCurve::left`), which
is the term a torus needs. A border at 800 bands in place of 8 (its mutant
16) hardly lowers the losses.

**P2**: an answer is lost and none is wrong, on faces a few microradians
high or stations beside an edge, and no body is known to meet it. The cost
falls on every spline-bounded torus face.

## Closed

PR 10170: a torus's and a sheet's parallels take the two surfaces that a
cone's and a sphere's do. The sphere stands until the torus's normals climb
out of the leg's plane by less than one in 8, and then the leg's own plane,
with what it leaves in the meeting's reach (`Square::reach`). The cone of
the normals is gone, and the window by each equator with it.

On the review's random faces, one binary, the same seed, the stations that
the plane's reading alone places: on strips and annuli 1, from 11, and on
slender quads 2, from 4, over about 3,500 stations each. Every one by an
equator is read, the two named above among them, and no side is wrong. The
rest are not by an equator. At named faces by the equators none of 49,312
is lost.

**What it costs is no window's.** One placement on the torus above costs
1.7 times the plane's reading beside splines of 10 spans and twice it
beside splines of 60, and the same beside circle arcs. That is the walk's
price for a sphere over a plane, where the plane read a wrong side.
