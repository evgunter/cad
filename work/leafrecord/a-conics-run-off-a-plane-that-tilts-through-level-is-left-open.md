---
id: a-conics-run-off-a-plane-that-tilts-through-level-is-left-open
kind: issue
title: A conic's run off a plane that tilts through level over a box is left open where the walk of its pieces read it off
status: open
opened: 2026-12-28
priority: P3
cost: E
---

PR 11963 reads a circle's or an ellipse's run on a plane at its highest and lowest points (`carrier_distance::at_the_crests`), and no longer in
pieces. Over a box in which the plane tilts through level with the conic, those points change places from member to member. Where the
tilt is enough that a point near one end is off at some members and one near the other at the rest, the hull of the two decides nothing. The walk
of the pieces read some of these off: it came by a piece whose middle the tilt does not move, and which is off at every member.

**Measured** 2026-12-28 at ε 1e-9: 5,000 drawn boxes on each of three seeds of the author's (not shown to be the review's), moving the plane's
height, its tilt, the conic's size and centre and the run's ends, one or two at once. The ends of the run are not decided off.

| | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| `Sym<Interval>`: `Stays` lost to the walk | 0 | 0 | 0 |
| `Sym<Interval>`: `Leaves` lost | 5 | 2 | 3 |
| `Sym<Interval>`: won, all `Stays` | 329 | 353 | 350 |
| `Interval`: `Stays` lost | 1 | 0 | 0 |
| `Interval`: `Leaves` lost | 5 | 1 | 2 |
| `Interval`: won | 329 | 357 | 355 |
| `f64`: lost | 0 | 0 | 0 |

The runs are 1.4 to 5.8 radians long. The one `Stays` is a run whose end moves, on a plane tilted by 0.69 against a semi-axis of 100.

**A drive that splits gets there.** With each symbol of the box cut in halves eight of the ten are answered on every part, one more on quarters
and the last on eighths. A second draw of 15,000 lost fourteen more: twelve are answered by eighths, and two with the tilt cut in 64.

No document is known to meet one.

**A lead**: a run of half a turn or more has points on both sides of its centre's height, or at it, so its farthest point is no nearer to the
plane than the centre is. One reading of the centre, where the crests are undecided, would answer eight of the ten. The other two are 1.45 and
1.52 radians long.

**Done** when a drawn box of this kind that the walk reads off is read off, or a drive is shown to reach it by splitting.
