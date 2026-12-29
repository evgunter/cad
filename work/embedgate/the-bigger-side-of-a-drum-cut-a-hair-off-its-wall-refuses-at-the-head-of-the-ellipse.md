---
id: the-bigger-side-of-a-drum-cut-a-hair-off-its-wall-refuses-at-the-head-of-the-ellipse
kind: issue
title: The bigger side of a drum cut a hair off its wall refuses Floor at an edge's head, where the plane and the cylinder part at 1e-5 and less
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## Finding

`sweep::all` `a_rigid_turn_keeps_a_slivers_volume::the_faces_beside_a_slivers_ellipse_run_its_width`
splits a unit drum by a plane leaning ψ off its wall. On merge 6's tip
(`a0016677372`, ε 1e-9) the split refuses in five of its eight poses, all with
ψ of 1e-5 or 3e-6. So the test reads 12 faces of the 32 it needs and is red.

It is the bigger side that refuses, never the sliver: `Floor`, at the `Head` of
one edge, faces `2v1` (a plane; which one is below) and `4v1` (the cylinder).

| ψ | φ | edge | length reached | the gate's tip | main `d050351e01e`, asked directly |
|---|---|---|---|---|---|
| 1e-5 | 0 | 12v1 | 3.347e-15 | refused | no answer in 400 s |
| 1e-5 | 0.4 | 14v1 | 3.451e-15 | refused | the same refusal, 12 s |
| 1e-5 | 2.2 | 14v1 | 3.465e-15 | refused | the same refusal, 13 s |
| 3e-6 | 0.4 | 14v1 | 3.010e-15 | refused | the same refusal, 39 s |
| 3e-6 | 2.2 | 14v1 | 3.014e-15 | refused | the same refusal, 38 s |

Main's four are the same to the last digit of the length reached. The smaller
side of each of those four is `Embedded` there, in 31 to 74 s. Main's build does
not ask the question, so the test is green on main.

At ψ of 1e-4 and 1e-3 the gate refuses no pose.

## Read (2026-12-29): the `Floor` is cured, and the wall against the cut is left

**The faces**: `2v1` is the drum's lower end, not the cutting plane, and the edge
is the cut's ellipse, whose tip touches the lower rim. So the pair is the end
against the wall, and the end against the cut stops at the same head.

**The cause.** The head follows the ellipse off its tip, and its first piece,
1.1e-8 long, had a box 7e-6 tall. The ellipse has a half-axis of `1/sin ψ` and is
held at a point of the arc half a unit from the tip. Its form over a range is a
sum of terms as steep as the half-axis is long, which cancel as numbers and not
as enclosures: the box is about `√a` times too tall, for a half-axis `a`. So
nothing held the piece within the head's level, and halving it stopped at a
length under ε/8, where the head gives up. It stood 1.7e-15 off the face.

**The cure** (`topo::clearance::part_distance`, `about_its_middle`): a piece of a
circle, an ellipse or a spiric is held by its middle and its rate over the range
as well as by its form's box, where every reader takes it. The drum's ends are
then apart from its wall at all eight poses, on both sides of the cut, at rest
and turned. Rows:
`a_short_piece_of_a_long_ellipse_is_as_near_as_it_is_long`, and `sweep`'s
`a_drums_ends_are_apart_from_its_wall_beside_a_cut_a_hair_off_it`.

**What keeps this open.** The wall against the cut spends its pairs: `Budget` at
65,533 splits and 585 s at the first pose, on main `dd2b6988ed`. So the bigger
side is still refused, by another reading. Not traced. On the gate
`injective::bows_off` (PR 10600) signs that pair by the wall's bend, and main does
not have it.
