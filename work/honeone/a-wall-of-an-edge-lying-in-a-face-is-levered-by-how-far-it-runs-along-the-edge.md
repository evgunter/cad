---
id: a-wall-of-an-edge-lying-in-a-face-is-levered-by-how-far-it-runs-along-the-edge
kind: issue
title: The Boolean's reading of an edge lying in a face weighs a wall's lean by how far the wall runs along the edge
status: open
opened: 2026-12-30
priority: P2
cost: M
refs: [the-wedge-reach-counts-a-faces-run-along-its-edge]
---

Read from the code, not from a run.

`boolean::slit::walls_inside` (`crates/topo/src/boolean/slit.rs:3299`) asks
which side of a face each wall of an edge lying in it goes to
(`SlitRead::RiderWallSide`). It levers the wall's slope at `wedge_reach`, the
wall's reach from the middle of the edge, which counts the wall's run *along*
the edge. A wall 0.5 wide on an edge 20 long is weighed over 10, so a lean of
0.9 ε over its width, a wall flush with the face as far as it goes, reads as
18 ε, a definite side. The comment beside it says that a wall leaves the face by
how far it runs across the line. The function's own doc says "levered at the
edge's chord", which it no longer is.

It is the census's defect of
`line-wedges-lever-their-signs-by-the-edges-length`, in another reader, and one
more reader of `the-wedge-reach-counts-a-faces-run-along-its-edge`. For a planar
wall beside a line, `wedge_reach::sheet_run` is the run across.

**What a wrong side does.** `part_riders` reads it on the body that every
Boolean makes, for each edge of it that lies in one of its faces, so a user's
body can get here. With such a wall:

- leaning into the material, it counts as inside, and the edge is parted where a
  flush wall has no side by the slope and goes on to the bend and to
  `coplanar_wall_inside`, which refuses it as tangent or takes it as outside;
- leaning off it, it counts as outside, which can end in `Crossed`, a refusal
  that says the kernel is at fault.

Whether a body that a user can make has such a wall there was not looked for, so
this is P2. One that ends in a wrong result makes it P1.
