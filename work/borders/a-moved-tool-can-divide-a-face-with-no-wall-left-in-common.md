---
id: a-moved-tool-can-divide-a-face-with-no-wall-left-in-common
kind: issue
title: A moved tool can divide a selected face so that its parts share no wall, and the selection stays on one in silence
status: open
opened: 2026-12-25
priority: P1
design: true
cost: H
refs: [a-divided-face-or-edge-leaves-its-name-on-one-piece]
---


**What N2's rule does not hear.** The rule ("What a name cites bare") catches a
division whose parts share something that the name cites. Where a tool moves, it
can uncover a wall and divide the face in one step. Two designers reached this
on paper; **it has not been run**, and is to be run first.

- A land x 0..6, y 0..2, whose edge at y = 2 runs along three tools' walls: `A`
  for x 0..2, `B` for x 2..5, `C` for x 5..6.
- A hole at x 5..6, y 1..3 covers all of `C`'s stretch, and the land passes below
  it. Its name cites `A` and `B`.
- The hole is slid to x 4..5, y 0..2. The land is in two: x 0..4 cites `A` and
  `B`, and x 5..6 cites `C` alone. Nothing is shared, so the selection goes to
  x 0..4.

**What is known of a cure.** Stating the ends of every stretch does not hear it
either. A name that states the piece's whole outline would, and would break on
every trim, which N1 rules out. So it is a design question if it is real.
