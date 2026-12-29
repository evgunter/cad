---
id: a-fins-cut-with-a-pipe-is-refused-for-an-edge-into-a-corner-read-crossing
kind: issue
title: a fin's intersection with a pipe is refused at rest: an edge into a face's corner is read as crossed by one of its faces
status: open
opened: 2026-12-29
priority: P1
---


`sweep::all a_cusp_in_a_curved_wall::every_fin_through_a_pipe_finishes`
(`crates/sweep/tests/a_cusp_in_a_curved_wall.rs`, slow) cuts fins with a cusp
through round walls. At the default ε one of its 57 pipe results is built and
then refused by the at-rest gate:

    pipe, r 0.3, h 0.25, x0 0: Intersect: NotFinished { findings:
    [EdgeIntoCornerUnparted { vertex: 9v1, edge: 17v1, face: 4v3,
     cause: Cross(FaceKey(1v11)) }] }

The pipe runs from radius 0.55 to 1 about `y`, from `y = 0` to 2. The fin is
0.25 high, bounded by an upright line in the plane through the pipe's axis and
an arc of radius 0.3 that leaves the line's top along it, and is run out
square to that plane.

- **It is `into_corner_errors`' finding** (`crates/topo/src/tied_vertex.rs`)
  and no other check's: clean main `ea04d42367a` with the test's file added
  refuses the same fin the same way (hosted probe, run 52471462264). It is the
  only fin of the four walls that the reading refuses at the default ε. An
  earlier head of PR 11603 finished all 57, so a change of 2026-12 on main
  brought it; which one has not been looked at.
- The other two operations on the same fin finish, and so does the
  intersection with every other wall, so the refusal is taken for a false one.
  Which of the faces it names is the wall, the fin's flat or the fin's arc wall
  has not been looked at.

The row lets that one finding on that one fin through by name, and takes
the exception out with the fix.
