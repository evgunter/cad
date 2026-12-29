---
id: a-flat-centred-on-the-seam-between-a-bracket-slots-arms-refuses
kind: issue
title: A flat centred exactly on a ball's seam, between the arms of a bracket-shaped slot, refuses
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
branch: borders/ring-through-a-wall
---



## What a user meets

A ball of radius 1, one full revolve, with a slot shaped like a square bracket
round azimuth 0, where the ball's seam is, less a flat milled between the
bracket's arms. Cut, intersection and union all refuse:

> the solids' boundaries do not cross, and the Boolean cannot be sure whether one
> lies inside the other (a boundary arc of the sphere face meets the cut's
> meridian plane where its roots are not certified)

They do cross, in the flat's circle.

## Measured

`f64`, the default ε, on PR 11306 and with the holes of a cut ball homed, alike.
The flat's plane stands 0.953 from the axis, square to azimuth *a*, and its circle
reaches 0.3 up and down. The bracket is an upright at azimuths *a* - 28 to
*a* - 22, height -0.45 to 0.45, and two arms at *a* - 28 to *a* + 20, heights 0.4
to 0.45 and -0.45 to -0.4, each cut from radius 0.5 out in turn. Its mirror
refuses alike.

| Slot | *a* = 0 | 0.01 | 1 | ±5, ±20 |
|---|---|---|---|---|
| the bracket | refuses | builds | builds | builds |
| the upright alone, either arm alone, both arms, the upright and one arm | builds | builds | builds | not run |

## Not known

Why a cut along a meridian is asked for at all: the seam crosses the circle
twice at *a* = 0 too, unless the seam's piece between the arms is gone from the
drilled ball there. The refusal is that of the seam lying in the cut's own plane.

## Done when

The bracket builds at *a* = 0 with its volumes at 1.

## Done (2026-12-29)

The cut takes another meridian where the seam lies in its own
(`a-flat-across-the-mouth-of-a-balls-hole-refuses`). The bracket and its mirror
build at *a* = 0 with the volumes at 1. Why a cut is asked for there at all was
not looked into.
