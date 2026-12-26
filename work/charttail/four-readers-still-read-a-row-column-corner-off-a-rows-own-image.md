---
id: four-readers-still-read-a-row-column-corner-off-a-rows-own-image
kind: issue
title: Four readers outside the certificate still read a row/column corner as a row's own end, where the lift states the meet
status: open
opened: 2026-12-05
priority: P3
cost: E
refs: [a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner, the-lift-reads-a-rows-ends-as-points-at-f64-so-a-joints-two-rows-read-a-rounding-apart]
---


## Finding

From EMBEDSMOOTH's `embedsmooth/lift-corners` sweep (2026-12-05).
`[one-way.places]`' lift row: an image stores the line it holds and
its map, never its ends, and a joint's chart point where a row meets a
column is the meet of the two held values, read from the lift
(`Lift::joint_point`, `Lift::exit_point`). That lane moved the
embedding certificate (`clearance::boundary_of`, and the whole-patch
test `clearance::iso_bounded_domain`) onto the lift. Swept with
`rg 'pcurve\.eval\('` over `crates/topo/src`, then a second pass for
other spellings (`entry_exit_points(`, `image.eval(t0|t1|entry_t)`,
`.pcurve().eval(`), these still evaluate a row at its span's ends where
a lift holds the corner:

- `sector_face.rs`, `spline_normal`: the vertex's chart point is the
  half-edge's own pcurve at `t0` or `t1` (`body.pcurve(half)`, no lift
  read), to evaluate the spline's normal there.
- `chord_join.rs`, `RunImage::of` (read by `chart_island_winding`): a
  run's entry and exit azimuth and `v` are `row.pcurve.eval` at
  `row.entry_exit()`.
- `pcurves_rings.rs`, `Outer::of` (and `Piece::ends`): each row's ends
  are its own image's, and the joints between rows are segments bridging
  the two.
- `cover.rs`, `bounded_side_loops`: the straight loop's shoelace is
  taken over the images' ends `image.eval(t0)`, `image.eval(t1)`.

None of them compares two rows' ends at one joint for equality or
order: each reads a point (a normal's foot, an azimuth sum, a closed
chain whose joints are bridged by segments, an area's sign), so a
rounding between the image's end and the meet moves its value by that
rounding and decides nothing differently except at a sliver. That is
why this is P3. It is still a second spelling of a joint's chart point,
which the lift row names a defect, and a reader added beside one of
them inherits it.

Not readers of this shape (read and kept): `quad_lane`'s Green terms
and `joint_defect` integrate along the images and charge the gap at
each joint, so the image's own end is the one they need;
`spline_trim`'s reach and `pcurves::decision`/`site` read images to
decide the joint the lift then states; `chart_region::pcurve_entry`
and `replace_face`'s extracted row already take the lift's joint.

## What is needed

Each of the four reads its corner from the lift where it holds one
(`Lift::joint_point(i)` / `Lift::exit_point(i)`; `spline_normal` reads
the loop's lift for its face, or takes the joint from its caller), and
keeps its own image's end only where the lift has no meet.

## Merged from `two-readers-of-a-loops-corners-read-a-harmonic-lines-joint-through-its-map`

Its `chart_region` half is done (`pcurve_entry` reads the joint that it is
passed), and what is left is `Outer::of`, listed above. A harmonic image
with a constant channel is a coordinate line to the lift as well, so the
corner is wrong at an analytic chart's rim-and-ruling joints and not on a
spline chart alone. Owed with the fix: a row at `Interval` that a vertex
read through the map turns red.

## `RunImage::of` is gone (2026-12-24)

A wall island is read on the wall unrolled, whose sides run from the
chart point of each vertex to the next one's
(`crates/topo/src/loop_winding/wall.rs`), and not from a row's own image's
ends. The other three readers stand.
