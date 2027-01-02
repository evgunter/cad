---
id: a-tilted-plane-through-a-pockets-inner-corner-leaves-a-vertex-off-its-side
kind: issue
title: A pocketed drum cut by a tilted plane through the inner corner of a pocket refuses CellOffItsSide on one vertex
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the review of PR 10682 (N3), at eps 1e-9 and `f64`, on its head
e0c292b897 and on main alike: draw `drum2.12corner` of
`probe/reviews/10682/draws.rs` (`review/second-cut-ties`, never merge).

**Pose.** `topo::test_support::seamless_drum` of radius 1 about z, z -1 to 1,
less three boxes, in this order (x, y, z ranges):

| x | y | z |
|---|---|---|
| 0.38444741774345226 to 3 | -0.2615728371574401 to -0.06380095798875313 | 0.11939422362257995 to 0.36238085500552325 |
| -3 to -0.32861387160154154 | -0.37878108162345603 to 0.09585912692316054 | 0.13869713707533932 to 0.3014741865165778 |
| 0.05459062769527122 to 0.21905560905742594 | 0.3136311914054762 to 3 | -0.4343597882970274 to -0.03170719936137795 |

Cut by the plane through the third box's corner (0.05459062769527122,
0.3136311914054762, -0.4343597882970274), an inner corner of its pocket, with
normal along (-0.04014681969006495, -0.24729928826638092,
-0.6326858460992426).

**What happens.** Either way up the split refuses
`Finish(CellOffItsSide)` on a vertex, so one side holds a vertex that lies on
the other side of the plane.

**Not traced:** which vertex, and which step gave it to the wrong side. The
numbers above were worked out again from the draw's generator and not run
from this table.

**Done** when the pose answers, or refuses for a stated reason that is the
pose's.
