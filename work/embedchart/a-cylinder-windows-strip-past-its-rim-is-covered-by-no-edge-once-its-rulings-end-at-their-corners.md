---
id: a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners
kind: issue
title: A cylinder face's window reaches a rounding past its rim, and once its rulings end at their corners exactly no edge covers that strip, so a cell there is not read vacuous
status: closed
closed: 2026-12-06
pr: 8424
opened: 2026-12-05
priority: P1
cost: M
---

## Finding

Found by `embedchart/clip-end-k` (PR 8328) on merging main after
`embedchart/grid-on-line` (PR 8309). Measured on
`embedchart/clip-end-k-measure` (`PROBE_VAC`, `PROBE_DEP`, `CLIPK_EVAL`).

`self_intersection_proves_injectivity::a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`,
every length times 1.1, at `Interval`: the bore wall `1v11` against the
wedge's end cap `7v7` refuses `Uncertified { Departure }` across `20v1`
with clip-end K, and holds with the images' ends read by their maps
(main). The other four poses hold either way.

The wall's cell `u ∈ (2π, 5π/2)` (the window `[5π/4, 13π/4]` since
PR 8309, so this is the wedge's hole `u ∈ (0, π/2)` a turn on),
`v ∈ (−5.773159728050814e-15, 0.55)` holds none of the face: the wall
is cut away there. Its `v` low end is the window's
(`clearance::window_of`, a cylinder's `v` is the boundary's cover
`along` the axis, in 3-D), a rounding below the wall's rim `v = 0`. The
face's extent wraps in `u`, so `sheets` leaves `v` free and the
rectangle is the whole cell. `present_chart_in` finds no line reaching
the cell and three outside it (the two rulings at `u = 2π` and
`u = 5π/2`, the hole's top arc at `v = 0.55`), so `vacuous` asks one of
them to cover the cell's whole side:

- with the rulings' ends read by their maps, the ruling at `u = 2π`
  ranges over `v ∈ [−5.773159728050814e-15, 0.5500000000000014]`, the
  same rounding as the window's low end (one arithmetic, the descending
  ruling's `0.55 − 0.55·l`), and covers it: `Vacuous`;
- with the ends read as their corners (K), the rulings range over
  `[0, 0.55…]` exactly, and the strip `v ∈ (−5.8e-15, 0)` below the rim
  is covered by no edge, `5.8e-15` past `covered`'s `few_ulps(0)`: not
  vacuous, `Local`, and the pair splits to the floor at the corner
  `(5π/2, 0)`.

So main certified this cell only because the window and the map
rounded alike. The strip is outside the face (the wall's `v` is at
least `0` everywhere), but nothing the cell is read by says so: the
extent is the outer loop's and says nothing where it wraps (a band, a
ring), and no edge lies below the rim.

Pinned refusing there (`assert_refuses_at_the_wall_beside_a_cap`).

## What a fix needs

One of, each argued and with a red row:
- the window's `v` on a cylinder read from the face's chart rows (every
  loop) rather than the 3-D cover: on a cylinder `v` has no critical
  point, so a face's `v` lies within its boundary's (EMBEDWALK's
  `window_of`);
- `sheets` clipping an axis with no period by the hull of every loop's
  rows where the chart has no singular set, even where another axis
  wraps;
- `vacuous` reading a side's cover run on past a corner onto the other
  line, which covers the strip only where that line bounds the face
  there.

## Two readings of one vertex in one certificate (review A of PR 8328, m2)

The root under the strip: since PR 8328 a face's `Boundary` reads a
vertex two ways. `Use::image` holds an image's end at a corner as the
corner (`clearance::image_ends`, `corner_or_map`), while `Use::curve`
(the harmonic's closed form, read at the edge's span) and
`clearance::extent_of` (the face's extent, its own overlap meet) hold
the image's map at its end parameter. Here the extent and the window
agree with the maps and the cover reads the corners, and the strip
between them is read by neither. A fix should give the certificate one
reading of a vertex, the corner under the joint concession or the map,
for the images, the curve's span and the extent alike, or argue each
reader's choice. PR 8328 tried the extent reading the same lift points
and reverted it: on this face the extent wraps, so the sheet leaves `v`
free whatever the extent reads.

## Design (2026-12-06, two designers, converged)

Probed on `embedchart/design-cylinder-strip-A` (`PROBE_LOOPS`,
`PROBE_RECT`) and `embedchart/design-cylinder-strip-B` (`PROBE_STRIP`,
`PROBE_FIX`).

**Premise, corrected.** The cell's top side is not the hole's arc at
v = 0.55; it is the window's halving point 0.5499999999999976, because
the window's low end is −5.77e-15, a rounding past the rim. Cylinder
windows overhang their rim by 1e-16 to 1.4e-14 in every non-dyadic
pose; main certified this cell only because two roundings agreed.

**The window stays as it is.** It is the clearance's 3-D superset of
the face, read by the pair subdivision as well as the presentation. A
window taken from chart rows is a superset only under the joint
concession, and widened by the certificate slack (as the cylinder's u
is in `bounded_chart_window`) the strip comes back wider. The overhang
is ruled out by the presentation's extent, not by the window.

**One unit, two parts, landing together** (the clip alone moves
nothing, since `vacuous` reads the unclipped cell):

1. `sheets` (`injective.rs`): on an axis that is not periodic, on a
   chart with no singular set, the face's extent is the hull of every
   loop's lifted rows with corners met (`extent_of` per loop,
   unioned), even when another axis wraps. `Extent::Wraps` stops being
   all-or-nothing; its doc and `Boundary.extent`'s are corrected for
   the axis with no period. Every loop, not only the outer one: a band
   has two rims.
2. `vacuous` reads the rectangle clipped to the sheet, not the raw
   cell (the `vacuous(b, piece.surface, cell, …)` call in
   `present_chart_in`).

Pins: the ×1.1 pose is `Embedded` (the refusal pin flips back); a row
where the wall's sheet reads v exactly [0, 1.1]; a row where the
clipped rectangle is vacuous and the raw cell is not. Both designers'
targeted suites move nothing else.

Not built: `vacuous` running a side's cover past a corner (candidate
3), or accepting a partial cover: both hide the rounding. Later and
optional: fold `PeriodicChartWindow`'s u into the same hull, and align
`Use::curve` with the corner reading.

## Closed (2026-12-06, PR 8424)

Built as designed.
- `Boundary::loops` is new: the met hull of every loop, on the axis with no period only. It is built in `clearance::boundary_of` and logged in EMBEDWALK's log.
- `Extent::Wraps` carries it, gated by `chart_has_no_singular_set`.
- `sheets` clips that axis, and `vacuous` reads the clipped rectangle.
- The window is unchanged.

Soundness: v is a projection on the chart domain, an open map, so its extremes over a compact face lie on the loops' images. The ε-concession list names both new readers.

Results:
- The collar ×1.1 pose is Embedded, as are ×1.3, 0.7 and 3, as built and turned, at f64 and Interval.
- Every loop and the unlifted-loop guard are pinned on a seamless drum.
- The tour walk is identical to main (82/85).

Filed by the PR:
- `a-plane-tangent-to-a-hole-refuses-departure-at-its-plate-and-cutter-vertex-on-main` (P1, in progress)
- `a-wrapping-face-whose-outer-hull-is-dropped-leaves-its-axis-with-no-period-free` (P3)
- `a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point` (P3)
