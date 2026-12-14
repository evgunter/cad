---
id: a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span
kind: issue
title: past_the_end refuses with a point window (end, end) while the exact root stands bands inside the span, and window_at_an_end and window_off_face re-read that window
status: open
opened: 2026-12-14
priority: P1
cost: M
refs: [9147]
---


Filed by PR 9147's second delta pass (SCALAR), 2026-12-14, on review r1's second re-read of `900679ed4` (its E5). The site is on main: `past_the_end` predates PR 9147, and the same readings hold at `ad27299cd`.

**What.** `geom_brep::curve_face::composite::walk::past_the_end` answers a refused end as `Meeting::Stretch((end, end), fault)`, a window of one point at the span end:
- `Escalated` where the end's `ROOT_ON`, or the reach (`spline_composite_end_stretch`), reads in the band's gap;
- `Unsettled::Tangency` otherwise.

Review r1's fixtures (`ulp-start torus`: a span starting one ulp from a torus crossing, at ε 2e-13) refuse this way at three fixtures, while the exact root stands 2.4 bands inside the span. The window does not hold the root.

**Who re-reads a refusal's window.** Each reader below decides on the window, so a window that misses the root can hide it:
- `topo` `splitting/classify.rs` `window_at_an_end`: a composite window whose ends and centre all place at one end, with an `Escalated` or `Tangency` fault, is read as the recorded end's meeting. `edge_roots` then reads `refusal.found` as the answer and drops the refusal. A point window at the end is exactly that window, so the crossing 2.4 bands inside is not read.
- `topo` `boolean/face_reading.rs` (`window_off_face`): a window the face does not hold is dropped as no meeting. A point window at an end off the face is dropped, although the root inside the span may stand on the face.
- `topo` `boolean/reduce.rs` (~6430): reads the window's two ends against the span's ends.
- `topo` `region.rs` (~417): reads the window's centre against the leg.

So this is P1: a refusal whose window misses its root is a silent loss wherever one of these reads it.

**What would close it.** `past_the_end`'s window holds what it refuses: the end's stretch to where the residual is decided on the far side. Or, for the end, the bracket's reach about it. Never the end alone.
