---
id: an-arc-that-comes-slantwise-to-a-shared-corner-reads-as-undecided
kind: issue
title: A three-quarter wedge of a whole cone cannot be hollowed, because an arc that comes slantwise to a corner reads as undecided there
status: open
opened: 2026-12-29
priority: P2
cost: M
---


Found by `shell/open-conic-offset` (PR 12078, 2026-12-29). Run, not only
read.

A cone of base radius 1/16 and height 1/8, turned three quarters about its
axis and shelled at 1/128, refuses `ShellError::Escalated` at
`ShellRead::MovedWallsOverlap`, at ε 1e-9, 1e-6 and 1.37e-12. The margin is
between −9.2 and −9.9 ε. The cavity itself is sound: its two caps meet
only along their crossing line.

`walls_cross` (`crates/topo/src/shell.rs`) cuts both caps by the line their
planes share and takes away the joints, a shared vertex being widened by
twice the escalation width, 20 ε. `MovedWall::cut` keeps every arc piece
whose ball is not decided clear of the line, so one up to 10 ε clear stays
in, as a set of no width. An arc that leaves the corner at an angle θ to the
line stays that near for `10 ε·cot θ` along it. Here that is 14 ε, so the
points at its far end stand between 6 and 14 ε inside the widened joint. What is
left of them beyond it reads in band.

A quarter and a third of a turn build at the same three ε.

Pinned by
`sf2b_r2_probes::a_reflex_wedge_of_the_whole_cone_is_undecided_at_its_apex_corner`.

## What is owed

A joint at a shared vertex as wide as the arcs there make it: the pieces of
the cut that run on from the vertex without a gap are the joint, however far
they reach, or the widening is taken by the arc's angle to the line. A touch
away from the vertex must still refuse.
