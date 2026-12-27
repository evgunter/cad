---
id: an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none
kind: issue
title: The owed-end check reads no end on a cone, so an end's meeting dropped there would be answered in silence
status: open
opened: 2026-12-24
priority: P2
cost: M
---

No answer is known to be wrong today. This is a missing net.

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
