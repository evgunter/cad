---
id: a-holed-ball-poled-on-z-cut-twice-builds-a-body-of-the-wrong-volume
kind: issue
title: A holed ball poled on z and cut twice builds a body of the wrong volume, and every tier passes it
status: open
opened: 2026-12-26
priority: P0
---


Found by the re-review of PR 10944. Main at 986323f1e8ae and that PR's
branch answer it alike.

## What

The unit ball about the origin, poled on `z`, less a peg: the drum about
`y` of radius 0.15 from `y` = 0.5 to 1.5, turned by 1.2 about `z` and then
by 1.1 about `y`, which leaves a blind hole in the sphere. The holed ball
is cut twice across `y`:

1. the part above `y` = −0.2 is right, volume 2.679392247;
2. that part less everything above `y` = 0.2 returns `Ok` with volume
   **2.706555854**, larger than the body it was cut from. Tier 3 and tier
   3′ pass it.

The volume should be 1.232102: poled on `x`, on `y` or aslant it is, and an
integral that does not use the kernel gives that too. The meet of the same
two bodies refuses `ResultInvalid` with `CurvedSenseInverted`. The same
answers come at ε 1e-6, 1e-9 and 1.37e-12, and with three such pegs in
place of one.

## Where

Not traced. A sphere face read on its wrong side would explain both
answers: the meet's face is caught by its sense, and the difference's is
not. `CurvedSenseInverted` is check 6's; why it passes the difference is
part of the question.

## Done when

The difference has volume 1.232102 and the meet its complement in the first
cut, at every pole and the three ε; or both refuse typed. And a face on its
wrong side, as here, does not pass tier 3.
