---
id: a-placed-through-arc-bends-against-the-other-arc-modes
kind: issue
title: a freshly placed through-point arc bends the opposite way from every other arc mode
status: closed
closed: 2026-12-26
opened: 2026-12-25
priority: P4
cost: E
---


Found by inspection; not reproduced by running.

**What is wrong.** `Placing::side` (`crates/viewer/src/sketch.rs:4214`) is
documented as "`1.0` out of the loop (left)", and `placed` hands one `side`
to every arc mode. At `side` 1.0, with no direction bound at the tip, these
turn left, so the arc bulges to the RIGHT of its chord: `Bulge` (`b`
positive), `Center` (`ArcSweep::Ccw`), and the radius, sweep and arc-length
modes (`ArcSide::Left`). `Via` takes its through point from `Site::bulge`
(line 4824), which puts it to the LEFT of the chord, so that arc turns right.
`Site::aimed` (line 4737) has the other convention: a positive bulge puts
`through` at `+bulge * (dy, -dx)`, right of the chord.

**What shows it.** A chord from (0, 0) to (1, 0) at `side` 1.0: `Site::bulge`
answers a point with y > 0, and a positive `b` over the same chord bows to
y < 0. In a counter-clockwise loop, whose outside is on the right, a
through-point leg starts bent into the loop where the others start bent out.

**How far it reaches.** Only the numbers a new step starts with. `placed`
tries side 1.0 and then -1.0 and keeps the first that adds no refusal.

**Not settled.** `Site::bulge`'s own doc says left for a positive `side`, so
the choice may be meant; then `Placing::side`'s doc needs the exception. If
it is not meant, negate `bend` in `Site::bulge`. Whether a test pins the
present point was not checked.

## Closed

Reproduced. The other side was not meant: `Site::bulge` was written on
2026-12-10, when it was the only arc number placed, and the next day's
commit gave `side` to every mode with the point's place read as the turn.
Every mode now turns left at `side` 1.0, the through point by the same
`halfway` as an arc off a bound direction.
