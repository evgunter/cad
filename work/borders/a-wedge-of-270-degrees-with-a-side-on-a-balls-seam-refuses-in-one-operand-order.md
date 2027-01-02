---
id: a-wedge-of-270-degrees-with-a-side-on-a-balls-seam-refuses-in-one-operand-order
kind: issue
title: A 270 degree wedge with a side on a ball's seam refuses when the wedge is the first operand, or the ball meets it
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: borders/ring-through-a-wall
---


## What a user meets

A plain ball of radius 1, one full revolve, against a wedge of 270 degrees from
its axis past both poles, one side of it on the ball's seam. The ball less the
wedge builds, and the wedge less the ball refuses (`JoinDesync`,
`choose_roles` in `crates/topo/src/boolean/join.rs`):

> two bodies could not be joined into one: every chord arc separates a loose
> scaffolding pair

## Measured

`f64`, the default ε, on PR 11306. Found by its review, which saw it on main
(`fb0b155c24`) too. The wedge is a prism of radius 3 over heights -2 to 2, its
rim a polygon. Azimuths are from the seam.

| Wedge | Ball less wedge | Wedge less ball | Ball ∩ wedge | Wedge ∩ ball | Ball ∪ wedge | Wedge ∪ ball |
|---|---|---|---|---|---|---|
| 0 to 270 | 1.047197551 | refuses | refuses | 3.141592654 | builds | refuses |
| 23 to 293 | builds | builds | builds | builds | builds | builds |
| 0 to 170, 0 to 190, 0 to 330 | builds | builds | builds | builds | builds | builds |

So it is the pose and not the width alone.

**With holes flush with the wedge's sides** a wedge of 330 degrees does the
same, and with a second hole the refusal changes to an Euler operator's:

> mekr: loops LoopKey(2v1) and LoopKey(3v1) belong to different faces

Ball outlined as two arcs that meet at height sin 25°, wedge 0 to 330. Holes
are sectors from radius 0.3 to 1.6, and a peg is round, radial, from 0.2 to 2.

| Holes | The same three ops |
|---|---|
| sector 0 to 5, height 0.32 to 0.47 | every chord arc separates |
| that, and a peg of radius 0.05 at 330, height 0.1 | mekr |
| that, and a sector 326 to 330, height -0.41 to -0.3 | mekr |
| the peg or the second sector alone | build |

## Not known

Whether the `mekr` refusal has the cause of the first. The same three ops
refuse, and the hole that brings the first is in every pose of the second.

## Done when

Every op of both tables builds, with one volume in each order and with the seam
turned clear.

## Read 2026-12-26 (nothing run)

Where the words come from: `choose_roles` calls `best_arc`
(`crates/topo/src/boolean/join.rs`) only when both ends of the chord lie in one
loop and that loop is the face's outer one. It refuses when `capture_rank` gives
`Capture::Separates` for both directions. A run separates when it holds a loose
half that has no partner, or one whose partner is outside the run and is either
still in the loop being split or in a loop that is neither a ring of the face nor
one the joiner says may lie in it.

So the message covers several cases, and does not say which half did it. Next
step: print, for both directions, the first half that made `capture_rank` return
`Separates` and the loop of its partner, in the failing order of the 0 to 270
pose. The order that builds is the control.
