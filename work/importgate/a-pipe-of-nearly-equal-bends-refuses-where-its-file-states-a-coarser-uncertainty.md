---
id: a-pipe-of-nearly-equal-bends-refuses-where-its-file-states-a-coarser-uncertainty
kind: issue
title: A pipe of ours with two nearly equal bends refuses to re-import where its file states an uncertainty coarser than ε: the snap that makes the bends coaxial moves the later one off its far edges
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the review of PR 10588 (`review/PR-10588/report.md` on
`importgate/review-pipe-bends`, NOTE 1), and run again at that PR's head
and after its fixes.

`path_sweep` builds a tube along two bends whose rings differ by d, and the
file it exports comes back at the ε it was built at. The same file, its
`UNCERTAINTY_MEASURE_WITH_UNIT` rewritten to a coarser one, as other tools
write it, refuses for some d. 353 such pipes (d from 1e-11 to 1e-2 m, six
sizes, nine shapes) at ε 1e-9:

| stated | refuse |
|---|---|
| 1e-8 m | 13 |
| 1e-7 m | 47 |
| 1e-6 m | 62 |
| 1e-5 m | 90 |
| 1e-4 m | 116 |

The smallest: a tube of 0.25 m, a quarter turn on a ring of 1 m, then
0.5 rad on one of 1 m + 1e-7 m to the same side, stated 1e-6 m.

**Why, by what they say:**

- **"no intensional description certifies"**, on an edge at the pipe's far
  end (the largest cause from 1e-5 m). The two rings' axes read as one line
  at the file's band, so the snap catalogue makes them coaxial
  (`crates/step-import/src/snap.rs`, `coaxial`) and moves the later ring by
  about d. The edges on its far side stay where they were, d off the wall.
  Read from the code and the residual, which goes with d; not traced in a
  debugger.
- **`SnapRelation` or `OneRecord` in the band**: d itself lies between the
  stated uncertainty and ten times it, so whether the axes, or the two
  rings, are one is undecided. It is d ten times larger or smaller that
  decides it, and no lever of the user's makes this pipe another.
- **"an edge between two records of one torus"**: the two bends read as one
  torus, whose own row is
  `an-edge-between-two-records-of-one-surface-one-record-does-not-join-refuses`.

`[tolerance.boundary]` promises that our own export imports at the ε that
it states, and it does. A coarser statement over the same sound geometry
is what another tool writes, and it should cost the file nothing.

## What would close it

A relation is made exact only where the build at the run's band needs it
so: the two bends share a section circle without being coaxial. Where one is
made, the edges on the surface that moves are rebuilt on it, or the move is
bounded by what they can take. The table above, all in.
