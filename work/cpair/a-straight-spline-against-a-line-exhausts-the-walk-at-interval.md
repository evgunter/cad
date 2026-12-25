---
id: a-straight-spline-against-a-line-exhausts-the-walk-at-interval
kind: issue
title: curve_pair::meet refuses Exhausted at Interval where a straight cubic crosses a line, at every sine, where f64 reads one meeting
status: closed
opened: 2026-12-22
priority: P2
cost: M
closed: 2026-12-25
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
SCALAR's row above no longer waits on it: a crossing on a trim edge
reads the edge at both scalars, `Interval` at a point of the spline it
searches for beside each edge (`face_reading::on_the_trim`). The two
scalars still do not read alike in the band's gap: there `f64` refuses
with the margin it read, and `Interval` refuses as unread
(`face_reading_rows::an_interval_crossing_is_read_against_the_trim_or_refused_as_unread`).

## Closed (2026-12-25)

Cured by the unit of `main-red-a-boxed-lofts-two-copies-escalate-four-contacts-the-nominal-does-not`:
a meeting already found answers for its own stretch (`curve_pair::walk`, "A found meeting answers for its stretch"). The walk halved the pieces about the meeting until its budget was spent. The poses of the table
that are straight and at `Interval` meet once, by `answered_rows::a_straight_spline_meets_a_line_once_at_interval`.
