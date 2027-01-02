---
id: a-ball-less-a-touching-block-a-post-and-a-rod-refuses-in-one-tool-order
kind: issue
title: A ball less a block, a post and a rod that touch refuses in one order of the tools: a chart cut's piece with one face on both sides
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## What a user meets

A ball of radius 1.5 about the origin, its poles on x, less three tools in one `Subtract`:

- `h`: a rod of radius 1 along z, right through;
- `t`: a block x ±2, y from -2.2 to -1, z ±0.6, whose side touches the rod's wall from
  outside;
- `u`: a post x ±1, y ±4, z from 0.4 to 1.4, as wide as the rod.

Listed as `t`, `u`, `h` it refuses: "a chart cut's piece with one face on both sides joins
no section circles". The review names no other order that does.

Found by the second review of PR 12314, and not run again since. Before that PR
main refused the scene too, a step earlier, as a contact between two faces that the
cut both divided.

P1: a plain verb that refuses as a kernel defect, on one drawn scene.

## Why

Not traced. The scene is `tools7_ball_half_0` of `review-probes/bore-12314/gen.py` (`tools 60`),
run by the harness in `review-probes/cut-apart-12180/`, on
`doors/lists-keep-their-entries-review`.

## Done when

Every order of the tools gives one solid and one table of names.
