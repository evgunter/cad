---
id: a-hole-at-the-joint-of-two-lengths-of-one-seam-each-refuses-by-its-own-arcs
kind: issue
title: A through hole drawn in two arcs refuses at the joint of a rod united from two lengths of one seam each, and the same hole in one arc builds
status: open
priority: P1
cost: M
opened: 2026-12-29
---

Found while drawing bodies for the shell's rows
(`crates/sweep/tests/shell_pipe_tee.rs`, `two_lengths`). The subtract refuses
`CurvedPierceUnsupported { operand: A, face: 4v1, edge: 9v3 }`, at ε 1e-6, 1e-9
and 1.37e-12.

A rod of radius 10 mm over `|z| ≤ 30`, united from two lengths that meet at
`z = 0`, each extruded from one arc that starts 35° round, less a rod of 6 mm
along `x` through both its sides, over `|x| ≤ 30`.

- The hole drawn in two arcs refuses, its own seams turned 0°, 40° or 77°, the
  run's at 35°, 36° or −36°, and with the upper length drawn from its other end.
- The hole drawn in one arc builds, at the same nine poses, both ways up.
- The two-arc hole builds where each length is drawn in two or three arcs, and
  where it goes in at one side alone.

So whether it builds turns on seams that nobody drew. The cause is not traced.
`work/orbit/idealized-sweep-refuses-a-rim-crossing-by-the-loops-authored-start.md`
has the same refusal, decided by how a loop was drawn.
