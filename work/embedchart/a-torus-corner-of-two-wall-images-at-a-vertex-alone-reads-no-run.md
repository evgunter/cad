---
id: a-torus-corner-of-two-wall-images-at-a-vertex-alone-reads-no-run
kind: issue
title: A torus corner of two wall images at a vertex the pair shares alone is read by no run: alone_run reads a plane's and a cylinder's conics only, so the fat corner bar's vertex-alone two-wall corners stay Structural
status: closed
opened: 2026-12-05
priority: P2
cost: M
closed: 2026-12-17
branch: embedchart/p2-triage
pr: 9544
---

## Finding

Found by `embedchart/torus-wedge` in its sweep for the other
`Structural` returns a two-wall corner reaches. Measured on
`embedchart/torus-wedge-measure` (census door `TMP_GATE`, stamps at
`reading_in`'s vertex-alone arm and `beside_curve`'s unread corner, dev
opt-level 1), after that branch's fix:
`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` has
32 asks that refuse at the depth floor (`Depth { 40 }`) with the plane
presented and the torus `Structural` at a corner of two wall images at
a vertex the pair shares alone. Before the fix the same 32 refused the
same way (the 56 asks that were not the wedge did not move).

`reading_in` (`injective.rs`) reads a corner at a vertex the pair shares
alone only through `alone_run`, which admits a plane's and a cylinder's
chart and two arcs on conic carriers (`Curve3::Circle` or `Ellipse`),
the other under a turn. A spiric is neither, and a torus is neither
chart, so the corner has no reading and `beside_curve` types the face
`Structural` at the vertex.

## What a fix needs

The conics and the turn are what `past_read` rests on there: of the run
only the vertex has the vertex's image, so the zero, which is read only
past the vertex, holds no point of the shared cell but `V`. A spiric oval
meets each point once over less than its turn, so the same premise may
hold for a wall image's arc under a turn of its own parameter, and
`walls_run` (the same branch) already argues the run's copies apart on
a torus. Trace a body to the cell first: which of the arms past
`alone_run` (`present_curved`'s run, `graph_of` at a vertex alone)
refuses next is not measured. Sibling of
`a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant` (a
parallel and a wall image at a vertex alone, the quadrant reading).


## 2026-12-07: six more asks reach it (`embedchart/sharp-notch-two-piece`)

With the notch read, the fat bar's B5 `T ∪ P` asks (the fat torus, and
the one-face torus with its vertex at 0 and at 1, each as built and as
read) no longer end at the separator. They end here:
`reading:alone-walls`, `beside_curve:unread-corner`, the torus
`Structural` at the bar's vertex against a plane `Of`.

## Closed by `embedchart/p2-triage` (2026-12-17)

Re-measured on main `bf4bee2c0d` through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`.
`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` is
253 E / 12 R at `f64`. Every one of the 12 is `Uncertified { Departure }`
across an edge (8 across `3v1`, 4 across `30v3`): the seamed-torus
refusals of the parked seam row. None is at a vertex the pair shares
alone. The row had 32 such asks, plus the 6 of 2026-12-07. What moved
them was not bisected. PRs 9422 and 9443 are on main and changed this
body's count (241 / 24 → 253 / 12 in the log).
