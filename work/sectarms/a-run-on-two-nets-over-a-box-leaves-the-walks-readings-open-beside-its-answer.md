---
id: a-run-on-two-nets-over-a-box-leaves-the-walks-readings-open-beside-its-answer
kind: issue
title: A run on two nets read over a box leaves the walk's undecided readings beside its answer, so no box with it certifies
status: open
opened: 2026-12-30
priority: P2
cost: M
---

`walked` (`crates/geom-brep/src/curve_pair/walk.rs`) reads each span's ends
against the other, the witnesses and `runs_on` before it asks `in_step_run`.
Where that finds the run, the answer rests on `InStep` alone. What the earlier
readings left undecided stays on the record all the same, since an answer over
an open reading stands beside it (`geom_core::k_stats::read_in_turn_with`). No
leaf certifies on such a record.

Measured on a cubic against its copy one degree up, whole against whole, at
`Interval` with no width: one run, `Same`, nothing beside it, and 445 readings
left open (`FootClear` 228, `FootPiece` 132, `Run` 84, `Crosses` 1). The same
copy on the same net leaves none: `one_spline_run` answers before the walk.

It costs a refusal and no wrong answer. At `f64` nothing changes.

## Done when

A pair that reads as one run on two nets leaves on the record what the run rests
on, and a row at `Interval` counts nothing left open for the pose above. The
places that the stretches are taken from only choose what `InStep` is asked of.
