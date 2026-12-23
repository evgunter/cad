---
id: a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner
kind: issue
title: A torus face's corner between a section spline's row and a spiric wall image, just past three quarters of a turn, is read by no corner
status: open
priority: P1
opened: 2026-12-23
cost: M
refs: [a-toruss-coordinate-line-corner-beside-a-projected-section-row-is-read-by-no-corner-reading]
---


## Finding

From the landing census (`origin/embedgate/landing-census`,
`probes/landing-census/raw/corners.tsv`, f64, ε 1e-9). In
`sweep::all germ_plane_torus_frame::a_general_pose_builds_to_its_volume`
the at-rest question refuses two torus/plane pairs, `Uncertified`,
`Departure`, as stuck together with no lens. On each the torus is stuck at
one corner: `3v1` at vertex 8v1, and `10v5` at vertex 19v1. Both corners
turn by 270.19 degrees on the face's side.

The shared edge is a section spline (`Nurbs`, a projected row) and the
other edge a spiric, whose image on the torus is a wall
(`WallImage`). Two bodies of that test hold the corner, once each.

## The site

`reading_in` (`crates/topo/src/injective.rs`). The shared edge is curved
and no wall image, the next edge is curved, and the angle is decided. So
the corner is a `Reading::Curve`, which on a chart with a periodic axis
reads the shared curve alone and only where the next edge leaves onto the
face's side. Here it leaves onto the other side, and the reading as one
run is offered only where `runs_through` holds, which a torus's chart does
not. That much is read off the code; the exit was not traced on this body.

## Traced on the bodies (2026-12-23)

On main with PRs 9967, 9971 and 10029 and the obtuse-corner change, f64,
ε 1e-9. The general pose reaches 14 bodies in 15 minutes, and 8 refuse, each
on torus/plane pairs across the section after 142 to 176 splits. Three were
read, with the same leans and the same readings: torus `3v1` with plane
`9v1` at edge 16v1, stuck at 8v1 (and met at 10v1); plane `5v1` with torus
`10v5` at 31v1, at 19v1 and 20v1; plane `4v3` with torus `7v3` at 15v1, at
7v1 and 9v1. At each vertex the torus holds the section's projected row
(shared) and a spiric, and reads `Structural`; the plane is stuck there too.
The other five were not read.

## One corner, in coordinates

The donut is `R = 2`, `r = 0.5` about `y`; the bar B3 is a 0.02 m square
prism along `d = (0, 0.3, 1)/1.0440` through `(0, 0.25, 2)`. It goes through
the tube, so each torus face that keeps the outside of the bar has a square
hole of four edges. Two opposite edges lie on the planes `x = ±0.01`,
parallel to the torus's axis: **spirics**, whose images are walls, almost
meridians. The other two lie on the bar's oblique sides: **section
splines**, projected rows, almost parallels.

The corner at 8v1 of torus `3v1` (computed from the surfaces; the traced
body's 270.19 agrees):

| | |
|---|---|
| `V` | `(0.01, 0.092117, 1.508526)` |
| angle of the face at `V` | 270.193 degrees (the hole's is 89.807) |
| shared edge | the row, curvature 0.733 per metre, 0.336 of it in the torus's tangent plane |
| next edge | the spiric, curvature 2.000, 0.013 of it in the tangent plane |
| lean, over the edge's 0.02 m | −0.01999989 m: decided, onto the far side |
| partner | the bar's side `9v1`, a plane, 62.7 degrees from the torus along the row |
| the partner's corner at `V` | the row and the bar's straight edge, 90.42 degrees or 89.58 |

The other seven corners of the two holes are 269.79, 269.91, 270.10 and
270.19 degrees, each twice (the last counting this one).

## Why each reading declines

- **The shared curve alone** (`present_curved`): the next edge has to leave
  onto the curve's face side. It leaves onto the other, decided, so
  `Structural`.
- **The two edges as one run**: offered on a chart with no periodic axis
  (`runs_through`), for two wall images (`walls_run`), for two shared edges
  (`shared_run`), or at a vertex shared alone (`alone_run`). This is none.
- **The shared curve as a wall** (`present_wall`): the shared edge is the row,
  which is no wall image.
- **A line corner**: neither edge is a coordinate line. At `V` the row is
  0.12 degrees off a parallel and the spiric 0.07 degrees off a meridian.
- **The notch** (`present_notch`, a torus's reflex corner in two pieces): for
  two wall images. Its first piece is the face above the shared edge and that
  edge continued past `V`, held by the graph separator on the carrier. A
  spiric's closed form continues; a projected row has none past its end
  (`extends_past_span`).
- **The quadrant at a vertex alone** (`present_vertex_corner`): the edge is
  shared, and a reflex sector has no plane through `V` that signs it.

## Whether the plane's cut carries over

A plane's reflex corner of two lines is cut by a ray `m` from `V` into the
face, between the edges' face normals. Each piece is the convex cone of one
edge and `m`, and an affine map makes both of a cone's sides coordinate axes
(`present_plane`, `pieces`).

- **The piece at the next edge carries over.** Its zero is `V` alone, and
  `present_quadrant` reads a cone with curved legs in the torus's chart, as
  `notch_wedge` does.
- **The piece at the shared edge does not, as it stands.** Its zero is the
  shared edge, here a curve and no side of any affine cone. The readings
  with a curved zero present a rectangle of the stored chart, cut only at a
  column (`graph_read`). The face's angle has to be divided so that both
  pieces are under half a turn, which here puts `m` between 90.2 and 180
  degrees from the shared edge. The shared edge is 0.12 degrees off a
  parallel, so a column through `V` is 89.9 or 90.1 degrees from it.
