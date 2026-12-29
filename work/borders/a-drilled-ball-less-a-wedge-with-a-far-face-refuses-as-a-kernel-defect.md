---
id: a-drilled-ball-less-a-wedge-with-a-far-face-refuses-as-a-kernel-defect
kind: issue
title: A drilled ball less a wedge whose far face cuts it too refuses, in five ways that turn on the hole and the seam
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
branch: borders/ring-through-a-wall
---


## What a user meets

A ball of radius 1 made as one full revolve, centred at height 1, with one
small slot in its side, less a wedge of 150 degrees whose edge is the axis. The
wedge is a triangular prism from the axis to radius 3, over height -1 to 3, so
its far face stands 0.776 from the axis and cuts the ball as well. Whether it
builds turns on where the slot and the ball's seam are.

## Measured

`f64`, the default ε, on PR 11306. The scenes with an asterisk were run on main
from before PR 11206 too, and read the same there. Scenes are in the format of
`analysis/review/ring-homing/zz_wall.rs` (branch
`borders/lost-regions-by-extent-review`): `s:azimuth,x0,x1,y0,y1,reach` is the
slot and `w:from,to,y0,y1` the wedge, azimuths from the seam. `m` is the
mirrored pose. Ops: D ball less wedge, E wedge less ball, I and U the
intersection and the union.

| Pose | Slot | Wedge | Refuses | With |
|---|---|---|---|---|
| m* | `s:198.402,0.173,0.256,1.589,1.743,1` | `w:-127,23,-1,3` | D, U | the result is not a finished body: a pole of a sphere lies inside a face, a face's loops do not bound one region |
| m* | `s:219.623,-0.317,-0.253,1.180,1.244,1` | the same | D | a shell of the body stands inside another piece's material: a kernel defect |
| m* | `s:374.354,0.111,0.244,1.597,1.773,1` | the same | D, E, I, U | a carried chord would cross its component's seat |
| m* | `s:37.395,-0.237,-0.164,1.443,1.549,1` | `w:23,173,-1,3` | D, E, I, U | an island's outer-loop references read different answers: the island leaves its face |
| any* | none | `w:-150,0,-1,3` | E, I | the sphere may meet the far face along a closed curve that crosses no edge |

With no slot and the seam 23 degrees clear of the wedge's side every op builds:
D 2.588752790, I 1.600037415.

With a slot at some places the last row refuses with a side-mixed section loop
in place of the closed curve.

## Not known

Whether the first four are one cause. In each the far face cuts the ball in
one circle, and three of the slots lie over that circle or close to it by their
azimuth, which was not checked by a drawing.

## The causes

Two. The first four rows are one: the ball is cut along the meridian through the
far face's circle, and the slot was left on the wrong piece. That is cured
(ORBIT's
`a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune`), and over
18 turns of each of the four scenes the four refusals are gone.

The last row was the closing of that cut: the face kept inside the wedge has two
boundaries, the wedge's sides and the far face's circle, and the ball's pole lies
beyond neither, but on the first. The closing takes it for the outline now
(`slit::at_a_pole`; LATHE's
`a-section-circle-through-both-chart-poles-leaves-a-cut-face-with-no-pole-to-read`).

A hole that the cut's meridian runs through still refuses, by another cause:
`a-flat-across-the-mouth-of-a-balls-hole-refuses`.

## Done when

Every op of the table builds, with the volumes of the same cut turned clear.

## Read 2026-12-26 (nothing run)

The first four do not stop in one place. "a carried chord would cross its
component's seat" is raised in `crates/topo/src/chord_join.rs` where a chord's
travel along its section, from departure to arrival, does not read positive.
"an island's outer-loop references read different answers" is
`read_paths_from` in the same file: the winding from two points of a face's outer
loop to the island disagreed. Its doc names the caller that reads it
mid-operation, `ring_run_turn` in `boolean/join.rs`. "a shell ... inside another
piece's material" is `pieces.rs`, over the shells of a body. The pole and
region words were not traced. So the first two stop while the sections are
joined, and the shell words come later. One cause upstream of all is still open.

## Done (2026-12-26)

The four holed scenes, turned to 18 places of the seam each, build in every op the
table names, and the ball with no hole builds each way round. Row: `sweep`'s
`a_wedge_with_a_far_face_leaves_a_balls_hole_alone`. The one cause upstream that the reading above leaves open
is the slot left on the wrong piece of the cut (The causes).
