---
id: an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none
kind: issue
title: The owed-end check reads no end on a cone, so an end's meeting dropped there would be answered in silence
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
---

This is a missing net, and answers fall through it (Measured, below).

`cross` ends with a check of its own (`owed_ends`,
`crates/geom-brep/src/curve_face/cross.rs`): a span's end decided on the
surface with no meeting to hold it is refused, on the meter
`CrossRead::EndOwed`. It reads the end through
`carrier_distance::end_reading`, which asks `carrier_distance::distance`, and
that has no reading of a cone. So on a cone no end is owed, and a method that
dropped an end's meeting would answer `Ok` with none. Shown by dropping the
spline walk's end meetings: the door refuses on a plane and answers nothing on
a cone. `window_rows::a_grazing_run_short_of_a_surface_is_its_ends_meeting`
holds the spline walk's meeting there; it does not hold the other methods'.

## Why it is not a one-word change

`carrier_distance::height` does read a cone. With `end_reading` asking it
instead, at ε 1e-9 one of the 1,356 rows picked goes red (those of
`curve_face`, `curve_pair`, `pair_section` and cones):
`pose_rows::a_span_through_a_cones_apex_is_through`. A circle that starts and
stops at the apex has the apex as its pose (`Pose::Through`), which is right
and is no meeting, and both its ends were refused as owed.

There is a second reason, read and not measured. `carrier_distance::reading`
answers `Unread` for a run on a cone, for want of a reach, so a meeting whose
run holds the end past the chord could not say so, and a right answer would be
refused.

## Owed

The check reads an end on a cone by `height`; an end at the apex is held by the
pose; and a run on a cone is read (`cone_reach` is what `between` uses). Then
the answers on cones before and after, with none that built refusing.

## Measured, 2026-12-26

On 30,000 circles near square to a cone, 10,000 per ε, each on one random
arc against the exact oracle (`conic_oracle::settled_meetings`): nine arcs
at ε 1e-6 are answered with an end unread, none in this draw at 1e-9 or the least ε (aimed arcs, below, find them at each).
Eight have an end 2.6 to 8.3 ε off, in the band's gap, which owes a
refusal. One has its stop 0.78 ε off, on the surface and joined to the
root 2.8e-4 rad past it, and answers no meeting. For example, a unit
turn's arc `[4.470882426737663, 6.15269455573638]` of a circle of radius
0.1511 about a cone of half-angle 1.2591, its crossing at
6.152973693924939.

Seven are answered so on `ad04cf3eee`. The other two were refused there by
the first-harmonic arm's root slack, which was wide enough to reach the
end. That slack is gone (`work/oneround/`,
`a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol`),
so this check is now the only net there.

## Measured on aimed arcs, 2026-12-26

A random arc seldom ends beside a crossing, and an arc that a split leaves
always does, so the count above says little about the need. On arcs whose
ends are aimed at the crossings (the review of `oneround/conic-root-slacks`,
circles and ellipses about a cone), about 23,000 partial arcs at each ε:

| ε | answered wrongly before and after the slack went | refused by the slack, answered wrongly without it |
|---|---|---|
| 1e-9 | 1,254 | 1,172 |
| 1e-6 | 913 | 656 |
| 1.37e-12 | 1,261 | 1,819 |

It is P1: an ordinary split can leave such an arc.

## Closed 2026-12-26 (`oneround/conic-root-slacks`)

- An end on a cone is read by the cone's elevation, a conic's or a spline's
  as a line's (`carrier_distance::reads`), so `owed_ends` asks it.
- A run on a cone is read by the cone's reach over that run
  (`carrier_distance::reach_over`), so a meeting past the chord says that
  it holds the end.
- An end at the apex is held by the pose, from the apex's copy nearest that
  end.

About 210,000 arcs aimed as above, over three seeds at the three ε, are
answered truly or refused, but for one: a turn short by 7e-11 m whose start
is held at the stop through the gap, which is
`splice/a-closed-carriers-end-held-by-a-run-across-the-spans-gap-is-not-ruled`.
At least six right answers are refused, all on ellipses that nearly lie on
the cone (`a-run-that-nearly-lies-on-a-surface-spends-its-pieces`, which also
counts circles that touch it or pass its apex).

*Seen beside it, on main too, and likely rather than shown* (PR 11711's second
review): at ε 1e-6 a conic that runs by the apex can come within 8.8ε of the
cone between its meetings and be answered with no window there, five arcs of
the reviewer's draw, four of them answered so on main.

Rows: `curve_face::cone_end_rows`.
