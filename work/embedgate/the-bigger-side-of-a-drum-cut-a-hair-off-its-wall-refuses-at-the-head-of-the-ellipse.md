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
one edge, faces `2v1` (the cutting plane) and `4v1` (the cylinder).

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

**Not read:** why the head's reading stops there. The length reached is 3e-15,
six orders under ε, so the head has all but no length, and the rest starts at
the vertex.

**To ask first:** the walk's order past the depth floor, whose lane has this row.
Nothing holds it if that does not free it.
