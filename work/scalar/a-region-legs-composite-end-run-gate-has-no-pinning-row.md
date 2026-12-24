---
id: a-region-legs-composite-end-run-gate-has-no-pinning-row
kind: issue
title: region::landings sets a ring composite's end-run window aside by argument, and no row reds without the gate
status: closed
opened: 2026-12-14
closed: 2026-12-23
priority: P3
cost: C
refs: [9249]
---

Filed by PR 9249's fix pass (SCALAR), on its review's MINOR 2g.

**What.** `topo` `region::landings` (`crates/topo/src/region.rs`, the `Read::EdgeOverLeg` × `MeetFault::Escalated` arm of `set_aside_unless`'s closure) reads a window's centre as "a root in band of the edge's end", and sets the window aside as no meeting where that centre is off the leg's section or past the leg's end.

Since PR 9249 a ring composite's `Escalated` window at an end is the end's run, `geom_brep::curve_face::composite::walk`'s `end_run`. It runs from the end past the band's escalation into the edge, about K÷sine bands. Its meeting may stand anywhere on it, so its centre stands for no root.

The arm therefore returns `Ok(false)` (set the path aside on the window's margin) for `Door::SplineComposite` before reading the centre. That is argued at the site: a leg whose end or section boundary falls inside the run reads the centre on one side while the meeting stands on the other.

**The missing pin.** No row reds with the gate removed. PR 9249's review drove 36 legs past a spline arc's end in the gap (`sphere_region_spline_rows`, review branch `scalar/review-end-window` @ `801e69ec48e`, `review-probes/end-window/region-legs.txt`), and every one of topo's 253 `region` rows is green with and without the gate.

**What would close it.** A region fixture whose leg's end, or a section boundary, falls inside a composite end run, where the run's centre reads off the leg and the edge's meeting stands on it. The row reds with the gate removed (the centre reading drops the landing) and is green with it (the path is set aside typed).

## Closed (2026-12-23): the gate is gone

Branch `inside/ruled-face-spline-bounds`. The gate guarded a reading of
the window's centre alone. `region::meetings` now reads every such
window at its middle with a reach that covers it (`window_middle`), so
the run is no meeting only where every point of it is off the leg or off
its section. That is sound for an end's run as for any other window, and
the gate only cost paths: a spline ending at a cone's apex set aside
every ruling, one running away from the apex included. The pins, in
`ruled_region_rows`:

- `a_window_past_the_legs_end_is_off_it_only_where_its_reach_is`: a leg
  that ends inside the run is in band (red with the centre read alone),
  and one that ends clear of it lands nothing (red with the gate).
- `a_windows_section_side_is_read_with_its_reach`: a run that straddles
  the section's boundary is not dropped (red with the centre read alone).
