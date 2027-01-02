---
id: a-first-loop-on-a-face-lands-on-the-faces-corner
kind: issue
title: the first loop added to a profile drawn on a face lands at the face's frame origin, a corner of the face, half off it, not on the face or where it was picked
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Found by the daily UX drive of 2026-12-25 (an L-bracket: an L profile 40 × 30 mm with 4 mm legs, extruded 20 mm, a 5 mm hole through the long leg, a 3 mm fillet in the inside corner), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `66cac6143c`. The L is a path loop (`start at` (0, 0), `line to` (40, 0), (40, 4), (4, 4), (4, 30), (0, 30), then **Start (close)**), extruded 20 mm; the hole is drawn on the long leg's outer wall: `clickat 400 600` on that wall, `click "Add"`, `click "New profile on a face…"`, `click "New profile on a face"`.

## Finding

After the steps above, `click "Add circle loop"` adds a circle at
`x = 0 mm`, `y = 0 mm`, `radius = 5 mm`, and the picture draws it on
the wall's bottom-left corner: the face's frame origin, with half the
circle off the face, though the wall was picked at its middle and the
face is 40 × 20 mm.

`new_loop` (`crates/viewer/src/pane/profile.rs:1325`) places a new
loop "among drawn", the profile's own loops; a profile on a face starts
with none, so the first loop falls to the origin. The face it is drawn on
is the one thing that says where room is, and it is not read. The closed
row `a-new-circle-loop-lands-on-the-last-one` wanted a new loop placed
"where it is valid (inside the outline …)"; on a face the outline is the
face's.

A first loop could stand at the point picked on the face, or at the
face's centre, sized to it; then moving it is one edit instead of two.

Filed by the daily UX drive.

## Seen again on a revolved face (daily UX drive, 2026-12-26)

On a flanged bushing's band face (revolved about its axis, bore radius
5 mm), the first **Add circle loop** stands at the face frame's origin,
which there is the axis, with `radius = 5 mm`: the circle lies exactly on
the bore's edge, wholly off the band.

## Seen again on an end cap (daily UX drive, 2026-12-29)

On a 12 mm shaft's end cap, **Add rectangle loop** gives a 10 × 10 mm
square at the cap's centre: its corners stand 7.07 mm out, past the 6 mm
rim. The face is read for the frame and not for the size.

## Seen again on a tube's end cap (daily UX drive, 2026-12-30)

On a hollow elbow's end cap ("the start wedge cap of Hollow tube 1"), two
**Add circle loop** presses put a 5 mm and a 3 mm circle at the cap
frame's origin, which is the bend's centre, 30 mm off the cap: both are
drawn in empty space. Centring them on the pipe's end took knowing that
the cap's own centre is at `x = 30 mm` in its frame (the bend radius);
nothing offers "concentric with this face".

On a counterbore's 8 mm floor (daily UX drive, 2026-12-31), the first
**Add circle loop** is 5 mm in radius: wider than the floor it is drawn on.
