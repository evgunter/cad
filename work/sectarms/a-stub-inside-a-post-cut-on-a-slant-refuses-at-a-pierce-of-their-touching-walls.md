---
id: a-stub-inside-a-post-cut-on-a-slant-refuses-at-a-pierce-of-their-touching-walls
kind: issue
title: A stub inside a post cut on a slant, touching it along a ruling, refuses at a curved pierce at some seams, whatever its height
status: open
opened: 2026-12-29
priority: P1
cost: M
---


A post about `(-R, 0)`, `z` from −3 to 3, kept over the plane `z = s·y`, and a post of
radius `r` about `(-r, 0)`, `z` from `-h` to 0: the small one is inside the other's wall
and touches it along `x = y = 0`, where the slanted cut crosses the upper end of the
small one. The seams of the two are at three phases (0, 0.7, π/2), never alike.

At ε 1e-9, of 1,944 ops over five pairs of radii, four slopes and three heights (three
quarters or more of an op's poses build):

- `CurvedPierceUnsupported`, 201 ops, 192 of them inside: every op of a pose, most where
  the post's seams are at π/2 (147), at `h` = 3.8e-6, 3.1e-5 and 1 alike.
- `CarryRefused`, 38 differences, all inside.
- `EdgeInFace`, 19 differences, all inside, all at `h` = 1.

The other two ε give the same count of the first, and like ones of the rest. No cause
was looked for. Main refuses the same ops.

## Owed

The cause of each, first the pierce, which stops whole poses at every height; then each
op against its volume.
