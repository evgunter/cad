---
id: a-cylinder-face-is-re-anchored-before-its-parse-because-the-parse-reads-its-axis-point
kind: issue
title: A cylinder face's record is still slid to the face before its parse, because the parse reads its rims against the axis point and refuses at 1e-12 without it
status: closed
opened: 2026-12-18
priority: P3
cost: M
closed: 2026-12-24
---


Filed by the cylinder-shape lane (PR 9570) on review.

## What

`topo`'s `props::closed_form_of` (`crates/topo/src/props.rs:5215`)
still slides a cylinder's axis point to the face's mean vertex
(`surface_anchored_at`) before `curved_face_holding` reads it. Since
PR 9570 the cylinder's reading levers nothing off its axis origin, so
the slide no longer serves the flux; it is kept because the parse
before any reading measures each rim against the axis origin:
`require_rim_incidence`'s `props_rim_center_on_axis` reads `w`'s
distance across the axis (`across_axis`, `‖w × â‖ / ‖â‖`), with `w` the
rim centre less the axis origin
(`crates/geom-brep/src/props/curved.rs:1210`), and `props_cylinder_circle_off_axis`
(line 2569) likewise. With the axis origin standing far along the axis
from the face, `w` rounds at that distance, and at an ε of `1e-12`
the parse refuses records it admits once slid (the lane's first cut
without the slide failed topo's records at `1e-12`; that was measured
while the centre test still read `w − â(w·â)`, before `across_axis`,
which cancels a width along the axis to first order, so it wants
measuring again). So the `.datum`
half of `[geom-brep.face-anchored]` is not met at the parse: an axis
origin's place along the axis still decides whether a cylinder face is
read at all.

## Cure

Read the rim checks about the face's own anchor, as the reading does:
the rim centre's offset from the axis read through `Real::axis_foot`
at the centre (error-free at `f64`), rather than `w` rounded at the
axis origin's distance. Then drop the slide for cylinders in
`closed_form_of`. The rim checks are the circle-off-axis lane's
(`props_cylinder_circle_off_axis`, `require_rim_incidence`), so this
waits on it. Measure: the strip records of
`a_cylinder_face_reads_no_datum_at_a_lever.rs` at an ε of `1e-12`
with no pinned band, 200 km up the axis.

## Closed (NEARPOINT, `nearpoint/cylinder-axis`, 2026-12-24)

The parse reads each rim's centre and each ruling's ends by their feet
on the axis as stored, and the slide is gone. Measured as asked, the
strip records at an ε of `1e-12` with no pinned band:

- At `f64`, 10 km up the axis, the strips of 10 m to 2.5 km are read,
  their rims `1.6e-13` to `1.8e-13` off the stored axis.
- At 200 km they are still refused, and rightly: the 60-digit reference
  puts the stored rims `3.02e-12` off the stored axis, and the parse
  reads `3.02e-12`. Origins near 200 km whose rounding leaves the axis
  within `1e-13` of the rim are read
  (`a_tilted_rods_far_origin_reads_as_one_at_its_rim`).
- A 12.5 km strip is refused for its rims' tilt
  (`a-rims-tilt-off-its-cylinder-is-read-as-one-less-a-cosine-and-rounds-at-the-rims-radius`).
- At the interval scalar the axis's direction costs `2.6e-12` at 10 km,
  so these escalate there.
