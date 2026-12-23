---
id: a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently
kind: issue
title: main red: a stretch's halving stops on a tie its own steps build, so f64 and the box lane halve differently and twelve corpus witnesses part at the nominal
status: closed
opened: 2026-12-23
priority: P1
cost: E
branch: scalar/a-stretchs-halving-asks-nothing-of-a-tie
closed: 2026-12-23
pr: 10097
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

## Traced (2026-12-23)

`boss_union` on main, each probe printed. The tie above is real: after
the last halving the run's width less `first` is `+4.96e-24` at `f64`,
which halves again, and `[-2.98e-23, 3.97e-23]` on the box lane, which
stops. **It is one of three**, all in `reach_toward`:

- **The probes stand on the threshold.** `near_surface` asks for a point
  past two escalations and the step was a quarter of one, so on a span
  square to the surface the eighth probe is the threshold exactly. `f64`
  reads it off on one side of the crossing and not on the other; the box
  lane straddles on both, and doubles once more. A vertex's chord has it
  at the fourth probe.
- **A run of no length was divided by.** From a crossing at the span's own
  end toward that end, `first` is a division by zero, over one at `f64`
  and undecided on the box lane.

**`axis_projection`'s other predicates are not this cause.** With the
repair the lanes hold the stretch's two predicates in equal counts, and the
`pcurve_*` ones still differ by 2 and 4 each, as listed above
(`pcurve_chart_cut_side` 367:371 to `pcurve_envelope` 168:170 over the whole
document's definite verdicts), beside `bool_pair_gap` 326:485, the axis key's. Whether the `pcurve_*`
ones follow from the axis key was not traced.

## Closed by PR 10097 (2026-12-23)

`reach_toward` counts its halvings by the doublings that made the run,
steps by `29/128` of the escalation so that no probe of a square span
stands on a threshold, and divides by a run's length only once a probe is
proved short of its end. `a_run_asks_alike_at_f64_and_at_a_point_interval`
holds all three in the fast set.
