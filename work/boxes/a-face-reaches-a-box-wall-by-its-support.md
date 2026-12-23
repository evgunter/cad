---
id: a-face-reaches-a-box-wall-by-its-support
kind: unit
title: The session box reads each face's reach toward a wall as its support that way, by one reading of a carrier's crests
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: boxes/wall-support
pr: 10001
closed: 2026-12-23
---


## The question

The session box asks one thing of a face: how far does it reach toward
this wall? Stage 2 (`session_box.rs` `past_its_carriers`) answers it with
the world box of the face's cover. A cover is one region for every
direction, so it is loose wherever its kind's constraint is: a ball cut by
a box, a ball wedge, a torus face bounded by spiric edges. The tight
answer is already a reading in `cover.rs`. A linear function's greatest
value over a compact face is on the boundary, or at an interior local
maximum of the carrier. `face_support_along` reads that, for the offset
door alone.

Three readings hold this one argument apart today:

- `face_support_along`: the boundary's support, and the crest unless
  placed `Out`;
- `pole_side` (`face_cover_toward`): the same for a sphere only, as a cut
  met into the cover, which the census and the face-pair narrow phase read;
- `face_extreme_points`: the crests placed on the face, the box's inside
  read.

## Final state

- Stage 2 bounds a face toward each wall by the lesser of its cover's
  reach and its support that way. Both hold the face, so the lesser does.
  An unread support leaves the cover's reach.
- The argument has one home. The crest (`carrier_crest`), its placement
  and the bound that follows are read once, and the three readers above
  call it. If `pole_side` then narrows a torus too, that is the general
  form and wanted.
- A spindle's crest is derived rather than `Unread`: which critical points
  of `x·e` on its sheet are interior maxima, with its apexes, for a lemon
  (`R < 0`) and an apple (`0 < R < r`), and the case of `e` near the axis,
  where the maximum is a circle or an apex.

## Rows

`crates/sweep/tests/session_box_reach.rs` pins today's looseness and says
it is the measure of a fix: `a_ball_wedge_in_the_box_...`,
`a_ball_a_box_cuts_...`, `a_ball_cut_by_a_plane_tilted_...`,
`a_ring_torus_face_a_cut_leaves_...`, `a_lemon_in_the_box_...`, and the
free move's row. Each should admit where the body is in the box and refuse
as `Outside`, by its true overshoot, where it is not. New rows sample
points of each kind's faces in turned poses and hold every support above
them, and go red if a crest is dropped that the face holds.

## Closes

`a-sphere-face-through-both-poles-reads-its-whole-ball` as the session box
reads it. Re-state on
`a-torus-face-bounded-by-non-harmonic-images-reads-its-whole-tube` and
`a-spindle-faces-cover-is-its-whole-tube` what is left of each: the
cover's looseness for its other readers.
