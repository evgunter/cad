---
id: a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently
kind: issue
title: main red: a stretch's halving stops on a tie its own steps build, so f64 and the box lane halve differently and twelve corpus witnesses part at the nominal
status: dispatched
opened: 2026-12-23
priority: P1
cost: E
branch: scalar/a-stretchs-halving-asks-nothing-of-a-tie
---


Found by BOXES' axis-key unit (2026-12-23). It is main's own red: on main
`2c673e2a6d`, `editor-core`'s
`the_lanes_record_alike_at_the_nominal_interval` (slow set) fails for
`boss_union`, `corner_table`, `crossing_slots`, `die_composed`,
`die_pips`, `die_tool`, `heat_sink`, `kiss_carry`, `nested_islands_105`,
both `nested_islands_106` and `plate_param`, each at
`curve_face_stretch_order` or at the probe beside it
(`curve_face_near_surface`). At main `a835d55c04`, with that unit's change
in, all twelve recorded alike. The likely merge is PR 9799 (`b9913ee15e`), the last to
touch the file; it was not bisected. `loft_prism` is red there too, of
another cause
(`work/boxfinish/main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary.md`).

`axis_projection` parts here as well, once the narrow phase's axis set no
longer parts it earlier, and its pin cites this row. The twelve above are
not pinned: they are main's red to repair, not a listed difference.

**The site.** `geom-brep`'s `curve_face/stretch.rs` `reach_toward`. Its
probes double from the step `first`, so the run between the last probe
read on and the first read off is `first` times a power of two. `close`
then halves that run "until it is no wider than the step", asking
`below(first, hi - on)`. After the last halving the run is `first`
itself, so the question ends on an exact tie the steps build. The box
lane reads Zero and stops. At `f64` the midpoints round, `hi - on` can
come out an ulp wider than `first`, and the lane halves once more.

**What was measured.** In `axis_projection`, one node differs. By predicate,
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
