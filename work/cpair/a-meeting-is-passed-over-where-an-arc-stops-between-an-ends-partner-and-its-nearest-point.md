---
id: a-meeting-is-passed-over-where-an-arc-stops-between-an-ends-partner-and-its-nearest-point
kind: issue
title: No hole - no meeting is passed over where the arc stops between a line's end's own partner and its nearest point, since a level pair's end is within 4 zeros of the arc
status: closed
opened: 2026-12-24
closed: 2026-12-24
branch: boxfinish/a-short-arcs-two-ends
priority: P2
cost: E
---

**There is no hole.** Raised in PR 10287's last pass, from the proof: under the bend's
bound the page could not show that a meeting is never passed over, and a wrong answer
would have been a silent miss.

`crates/geom-brep/src/curve_pair/pose.rs`, "A root past a span's end", drops a root
where every end is proved within the escalation `e` of the other CARRIER or past the
way out. An end's own reading is taken against the other SPAN. So an end `E` within
`e` of its nearest point `N` on the carrier, its own partner `Q` on the arc just past
`e`, and the arc stopping between the two, would read clear, and what the walk came
from would be passed over.

That pose does not exist. The walk is asked only of a pair that the router reads
level: the line's lean times the nearer span's reach is within the zero `z`. So the
height cannot grow from a meeting to `E` by more than about `2z`, and `E` is within
`4z` of the arc, on the list or held. The page has the argument, with its premise
`e ≥ 4z`, which the kernel's `K` of 10 gives.

A review of PR 10598 found the argument, and measured it: 106,364 reads at `K = 10`
made for the pose, 9,672 of them with a real meeting, none missed. A narrower rule for
the end, `n = (√(e² − z²) − σz)/√(1 + σ²)`, saved no meeting there and turned 234 right
answers into refusals. It was built on that PR's branch and is not on main.

## 2026-12-24: closed, no hole
