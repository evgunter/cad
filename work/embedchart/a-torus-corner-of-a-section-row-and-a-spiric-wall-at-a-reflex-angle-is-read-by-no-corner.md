---
id: a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner
kind: issue
title: A torus face's corner between a section spline's row and a spiric wall image, just past three quarters of a turn, is read by no corner
status: open
opened: 2026-12-23
priority: P2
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
