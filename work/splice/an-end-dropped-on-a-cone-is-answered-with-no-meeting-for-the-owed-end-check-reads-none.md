---
id: an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none
kind: issue
title: The owed-end check reads no end on a cone, so an end's meeting dropped there would be answered in silence
status: open
opened: 2026-12-24
priority: P2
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
at ε 1e-6 are answered with an end unread, none at 1e-9 or the least ε.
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
