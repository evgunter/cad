---
id: a-straight-spline-against-a-line-exhausts-the-walk-at-interval
kind: issue
title: curve_pair::meet refuses Exhausted at Interval where a straight cubic crosses a line, at every sine, where f64 reads one meeting
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Found by SCALAR's trim-side unit (2026-12-22), measuring what
`a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` would ask
of this reader.

**What refuses.** `geom_brep::curve_pair::meet`, a straight cubic
Bézier 0.3 m long (its four control points evenly spaced on a line)
against a line it crosses, at `Interval` on point data:
`MeetFault::Unsettled(Unsettled::Exhausted)` after 100 to 280 ms. At
`f64` the same pair reads one meeting in 1 to 20 ms.

Measured on main `4dee0a21d8` by a probe that was not kept, at ε 1e-9
and 1e-12 alike:

| pose | straight, `f64` | straight, `Interval` | bent, `Interval` |
|---|---|---|---|
| crossing at sine 0.7, 0.1, 1e-2, 1e-3, the two curves 0 or 0.5ε apart | meets, all 8 | `Exhausted`, all 8 | meets, all 8 |
| leaning 0.3 to 1e-4 rad off the line, 0 apart | meets, all 6 | `Exhausted`, all 6 | meets, all 6 |
| leaning 0.3 to 1e-4 rad off the line, 0.5ε apart | meets at 0.3 to 0.01; escalates at 1e-3 and 1e-4 | `Exhausted`, all 6 | meets, except it escalates at 0.03 |

- "Bent" is the same cubic with its last two control points moved off
  the line by 2% of a unit. So the scalar and the straightness together
  refuse, not the crossing's angle. The cause inside the walk is not
  traced.
- A straight cubic 11ε or more from the line at its closest reads clear
  at `Interval`.

**Who meets it.** Any `Interval` reader of the boundary pass
(`curve_face::read`, `curve_face::located`) with a straight spline
edge. The refused member's window is the whole span
(`Span::window_near`), so the refusal is not confined to the crossing.
SCALAR's row above waits on it: DL5.2 asks that an `Interval` run and an
`f64` run read a crossing on a trim edge the same way, and today both
do.
