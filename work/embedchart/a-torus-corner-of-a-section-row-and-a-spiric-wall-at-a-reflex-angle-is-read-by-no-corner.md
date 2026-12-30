---
id: a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner
kind: issue
title: A torus face's corner between a section spline's row and a spiric wall image, just past three quarters of a turn, is read by no corner
status: open
opened: 2026-12-23
priority: P0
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

A fix is a run of a projected row on into a wall image on a torus, or a
notch's reading (`present_notch`), which reads a reflex corner as two
convex pieces.

## A door refuses at it today (2026-12-24)

From the rest ask's hunt, on main `f268050575`, f64, ε 1e-9. `topo::draft_faces`
asks the plane faces that a draft changes against the curved faces near them. The
donut `R = 20 mm`, `r = 5 mm` (parted at its equators), united with the box
`x` 16 to 40, `y` −32 to 8, `z` −2 to 10 mm, whose `−y` side is then drafted by
2 degrees, refuses:

    InterferenceUncertified { wall: 3v3, other: 4v1,
      refusal: Uncertified { shared: Edge(22v1), arm: Departure } }

No drafted wall touches the donut. So the row is P0.

The box's edge at `x` = 16, `y` = 8 mm runs through the tube. Where it leaves,
the plane `x` = 16 cuts the torus in a section spline (shared) and the plane `y`
= 8 in a spiric, and the torus face outside the box turns there by about 265
degrees. The torus is `Structural` at that vertex, the plane is stuck there too,
and the pair is refused as stuck together with no lens, in under 1 s.

The same corner refuses at rest, asked whole, at 20 mm:

| body | pair | at |
|---|---|---|
| that donut ∪ the box with `y` from −12 | `3v3`, torus `4v1` | Edge 24v1, 18v1 |
| that donut ∖ the same box | torus `4v1`, `7v3` | Edge 24v1, 18v1 |
| the donut ∪ a rod r 4 mm along `y` at `x` = 23 mm, 20 mm long | cylinder `1v11`, torus `5v3` | Edge 12v3, 14v1 |
| the donut ∪ a rod r 2 mm along `y` at `x` = 24.5 mm | the same | the same |

On the rods the partner is the rod's own wall, and the spiric is its flat end's;
the torus turns by about 277 degrees at the first.

## Six notched bends that refuse at an edge of this shape (2026-12-26)

Found by ONEROUND's corner-readings unit, on main `8199263fc2`, f64, ε 1e-9. A
tube of `R` = 2, `r` = 0.5 (metres) is bent through 1, 2 or 3 radians, its
profile split at 0 or at 0.3 radians, and the block `x` 2.2 to 3, `y` −1 to 1,
`z` −0.1 to 0.1 is subtracted at the middle of the bend. All six refuse,
`Uncertified`, `Departure`, at Edge 17v1: a section spline between the torus
`4v1` and a plane of the notch (`5v9` or `7v5`). A spiric leaves each end of
it, and the torus face turns there by about 270 degrees.

The corner is this row's. Whether the exit is the same is not shown: the search
ran out (`spent: Some(40)`) where the bodies above are stuck together with no
lens.

## Read 2026-12-26 (nothing run)

- Question: can the notch (`present_notch`, `crates/topo/src/injective.rs`)
  be the fix? Not by widening its gate `is_notch`, which today takes a
  torus's two wall images, or a cylinder's shared conic.
- Its argument needs the shared edge's own curve continued past the vertex,
  as one graph with the edge (`present_notch`'s docs, "`E` and `Econt`").
  Here the shared edge is the section spline. `is_notch`'s docs say that an
  edge "whose row has no form past the vertex gives the second piece no leg"
  (`notch_wedge`).
- The other edge, the spiric, is no obstacle there: it is only the
  quadrant's leg, "and may be any curve".
- So a notch here first needs a stand-in for the continuation, for example
  a chart line or a tangent leg past the vertex, with the first piece's zero
  still ending at the vertex. Whether the graph separator then has a carrier
  to follow there was not read.
- The exit is, by reading, `graph_read`'s `!runs_on` branch: a decided
  `Leaves::Reflex` on a chart with a periodic axis returns
  `Structural(Stuck::at(vertex))`. That agrees with the `Structural` reported.
