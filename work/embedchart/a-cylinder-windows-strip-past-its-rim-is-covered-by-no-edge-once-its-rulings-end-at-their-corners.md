---
id: a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners
kind: issue
title: A cylinder face's window reaches a rounding past its rim, and once its rulings end at their corners exactly no edge covers that strip, so a cell there is not read vacuous
status: open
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
