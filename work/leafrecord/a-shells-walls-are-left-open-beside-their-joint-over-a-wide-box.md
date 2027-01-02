---
id: a-shells-walls-are-left-open-beside-their-joint-over-a-wide-box
kind: issue
title: A shelled frustum is open over ±1e-3 at whether two moved walls cross beside the joint they share
status: open
opened: 2026-12-27
priority: P2
cost: M
---


A loft of two squares with half-sides 1 and 0.6 ± w over a height of 1, sealed
and shelled with a wall of 0.05. Measured 2026-12-27 on PR 11433 with the shell's
cavity gate leaving nothing on the record:

| w | leaves certified |
|---|---|
| 1e-7 | 1 of 1 |
| 1e-5 | 2 of 2 |
| 1e-4 | 16 of 16 |
| 1e-3 | none of 16, open |

It is open at `ShellRead::MovedWallsOverlap` (`crates/topo/src/shell.rs`,
`moved_walls_cross`), "whether the thin solid's walls and rims stay clear of each
other". On the leaf of ±6e-5 about the nominal the margin is [-6.2e-7, 2.9e-7],
and on the last 1e-4 of the box [-4.0e-7, 1.8e-7], against a band of 1e-9 to 1e-8.

The question is asked of what is left of two walls' overlap once their joint is
taken off. No member crosses, so each member drops every such piece at
`ShellRead::MovedWallsBesideJoint`. Over the wide leaf a piece beside the joint is
not shown to be empty, is kept, and is then open here. That is read from the code
and the members' answers, and not traced. Not known: which of the piece's ends is
wide, and whether it widens with the leaf or with its square.
