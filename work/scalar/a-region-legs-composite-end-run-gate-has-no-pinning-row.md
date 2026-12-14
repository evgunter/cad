---
id: a-region-legs-composite-end-run-gate-has-no-pinning-row
kind: issue
title: region::landings sets a ring composite's end-run window aside by argument, and no row reds without the gate
status: open
opened: 2026-12-14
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

## 2026-12-14: why `landings` does not call `end_meeting` (unit `a-recorded-end-reads-its-run`)

That unit makes `geom_brep::curve_face::end_meeting` the one reading of whether a window or a meeting is a span end's, with its allowance. A ring composite's end-run window is marked as one by `CrossRefusal::end_runs`. `landings` reads its windows through `geom_brep::curve_pair::on_surface`'s `MeetRefusal::Windows`, which carries the windows alone, so the mark does not reach it. Its question also differs: where a window's root stands against the leg, not whether it is the edge's end's meeting. The gate stays, now argued that way at the site. A row reaching it, as above, would also say whether reading the run off its middle with `window_middle`'s reach (which covers the whole window) is the better answer than setting the path aside.
