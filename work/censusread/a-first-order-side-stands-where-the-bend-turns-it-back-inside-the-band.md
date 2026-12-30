---
id: a-first-order-side-stands-where-the-bend-turns-it-back-inside-the-band
kind: issue
title: A first-order side is taken where the bend turns it back inside the band, so a drum that runs into its bore rests
status: open
opened: 2026-12-30
priority: P1
cost: M
---

Found by the review of PR 12323; it is on main as well.

## Finding

The link of one solid's tangent cones at a recorded self-touch takes an angle off
a face's tangent plane as the side of the face
(`crates/topo/src/link.rs`, `rest::first_order` and the readings after it). It
does not ask whether the face bends back over it within the run. Where it does so
before the two are a band apart, no reading ever sees them part, and the body
overlaps itself past that. The census and the gate both pass it.

The pose: a bore of radius 0.05903 and a drum in it of radius 0.0462 and height
7.564e-4, the drum's rim at a point of the bore's wall, its axis along the bore's
circle there, and its ruling tipped off the wall by 15 zeros at its end. The bore
has bent over the ruling by 4.8e-6 there, thousands of zeros at the default ε. The
gap in between is never more than 1e-11. With a bore of 1 and a drum of 0.5, 0.01
high, the overlap is 5e-5.

Of 300 such poses (five sizes, five leans of the ruling, four of the rim, the point
on the bore's seam or its wall, the drum with a seam there or none) main rests 41 at
each of three ε, every one an overlap and every one with the rim's lean at zero.
The table is `rim_poses` in `crates/topo/src/census/rim_attack.rs` on
`censusread/rim-review-quick`.

## Three ways in

- **A strict sign of an edge's ray**: the drum's ruling, where its seam is at the
  point. The review held these to the bend within the ray's own arm, which left 21
  of the 41.
- **The areas**: a drum with no seam at the point has no edge along the ruling, and
  its wall's half plane and the bore's tangent plane carry the same tilt.
- **A zero**: a lean of half a zero over a run of 7.6e-4 is no strict sign over the
  edge, and a decided angle between the two planes over a longer arm.

The second reading of such a cone near its point does not take any of these
(`rest::stands_near`). The first reading does.

## What would close it

By the ruling on what a touch answers for, an angle is taken only where the bend
cannot reverse it within the run, or where the two are a band apart first. The bend
is the most that the two can bend toward each other over the whole run, and not the
one at the point. A draft for the edges' signs is on `censusread/bend-guard`, not
yet run. Two rows were red under the review's guard and say what must not be lost:
`lens_rows::a_sheet_on_a_planar_face_along_a_line_is_the_void_its_bend_opens` and
`tangent_rows::a_tangent_link_reads_only_the_coincidences_its_faces_keep`.

