---
id: an-arc-that-comes-slantwise-to-a-shared-corner-reads-as-undecided
kind: issue
title: A slim cone's reflex wedge refuses to shell, told that its walls cross or left undecided, because an arc comes slantwise to a shared corner
status: open
opened: 2026-12-29
priority: P1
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

**A slimmer cone is told that its cavity crosses itself, which is false.**
There the arc runs on past the band, and the gate reads a decided crossing,
`ShellError::OffsetsCross`. Measured by a review of PR 12078, at the same
three ε unless one is named:

- base radius 0.2, height 1, wall 0.012, turned 270° or 330°, either way up;
- base radius 1/16, height 1/8, turned 330°;
- base radius 0.2, height 1, with a quarter bitten out past its axis, at
  every wall from 0.0002 to 0.016 (1e-9).

With the gate switched off, all 88 bodies of that review's family build, to
the volumes of an integral that is not the kernel's.

A quarter and a third of a turn build at the same three ε, and so does three
quarters of a wider cone (radius 1, height 1, wall 0.03). At 330° that one is
near the edge: at a wall of 0.03 it builds at 1e-9 and 1e-6 and is undecided
at 1.37e-12, and at 0.05 it is undecided at 1e-9, tip down.
P1: the refusal tells the user something untrue about their part.

Pinned by
`sf2b_r2_probes::a_reflex_wedge_of_the_whole_cone_is_undecided_at_its_apex_corner`.

## What is owed

A joint at a shared vertex as wide as the arcs there make it: the pieces of
the cut that run on from the vertex without a gap are the joint, however far
they reach, or the widening is taken by the arc's angle to the line. A touch
away from the vertex must still refuse.
