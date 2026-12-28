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

`apply_cut_ins` (`boolean/ops.rs`). The circle at `y` = 0.2 crosses no edge
of the sphere's face, so the face is first divided along a meridian. That
`mef` moves none of the face's rings, so the first cut's rim stays on the old
lune though it lies in the new one, and the join, which homes rings rightly
from there, sends it off with the piece above. What is left is the plain ball
below 0.2: a sound body of the wrong set, so no tier has anything to find.
The row is `orbit/a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune`,
and PR 11398 cures it.

**One cut reaches it too.** The ball less two balls of radius 0.2 about
`(−0.6, 0.8, 0)` and `(−0.6, −0.8, 0)`, poled on `z`, less everything above
`y` = 0.2, has volume 2.714336053 where 2.698837529 is right: the lower
dimple is filled in.

Balls dimpled, bumped, pegged and slotted, cut twice across `y` at four
poles, give 15 wrong volumes among 755 results, all poled on `z`, and none
with PR 11398's branch merged in. Each expression was held against itself at
the other poles, which needs no closed form.

## Done when

The difference has volume 1.232102 and the meet its complement in the first
cut, at every pole and the three ε; or both refuse typed. And a face on its
wrong side, as here, does not pass tier 3.
