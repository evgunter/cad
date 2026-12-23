---
id: a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently
kind: issue
title: A stretch's halving stops on a tie its own steps build, so f64 can halve once more than the box lane and axis_projection's vectors part at the nominal
status: open
opened: 2026-12-23
priority: P1
cost: E
---


Found by BOXES' axis-key unit (2026-12-23), on main `2c673e2a6d` with
that unit's repair in. It is where `axis_projection` parts next at the
nominal, and the parity test pins it here
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`):
`curve_face_stretch_order`, Negative at `f64` and Zero at the box lane.

**The site.** `geom-brep`'s `curve_face/stretch.rs` `reach_toward`. Its
probes double from the step `first`, so the run between the last probe
read on and the first read off is `first` times a power of two. `close`
then halves that run "until it is no wider than the step", asking
`below(first, hi - on)`. After the last halving the run is `first`
itself, so the question ends on an exact tie the steps build. The box
lane reads Zero and stops. At `f64` the midpoints round, `hi - on` can
come out an ulp wider than `first`, and the lane halves once more.

**What was measured.** One node of the document differs. By predicate,
`f64` against the box lane: `curve_face_stretch_order` 20:18 and
`curve_face_near_surface` 12:10, which is one halving more at each of two
stretches. The cause above is read off the code and fits those counts;
it was not traced step by step.

**A repair to weigh:** count the halvings by the doublings that made the
run, so nothing is asked of a tie.

The same node also differs in `pcurve_chart_placement` 500:508,
`pcurve_chart_cut_side` 338:342, `pcurve_chart_radial_moving` 250:254,
`pcurve_chart_orientation` and `pcurve_cylinder_chart_axial` 172:176,
`pcurve_cylinder_chart_incident` 176:180, `pcurve_envelope` and
`pcurve_interval_forward` 152:154. Not traced: whether these are a second
cause. The pin moves to them if they are.
