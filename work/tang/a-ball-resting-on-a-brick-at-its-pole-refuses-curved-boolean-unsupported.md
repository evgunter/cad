---
id: a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported
kind: issue
title: A ball resting on a brick at its pole vertex refuses CurvedBooleanUnsupported { Sphere } at every op, both orders
status: open
opened: 2026-11-30
priority: P1
cost: M
---


Found by a circle-kiss designer probing main 5c8dcc4210 (2026-11-30), off its question. Filed by the TANG orchestrator; not re-measured.

## Measured

A ball of radius 1 at the origin, poled +y, on a brick whose top is at y = −1, so the touch point is the ball's pole vertex. Every op in both operand orders refuses `CurvedBooleanUnsupported { Sphere }`. No row was found for it. It may be the pole vertex rather than point touches in general: probe the ball turned so that the touch is interior to its face before scoping a fix.

## Why P1

A ball resting on a plate is an everyday pose (verb breadth, `work/README.md` Priority), and its answer is closed form: ∪ is two solids touching at a point, ∖ returns the operand, ∩ is empty.
