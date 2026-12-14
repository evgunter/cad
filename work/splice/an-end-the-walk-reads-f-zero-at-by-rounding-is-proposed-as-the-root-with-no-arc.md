---
id: an-end-the-walk-reads-f-zero-at-by-rounding-is-proposed-as-the-root-with-no-arc
kind: issue
title: A span end where the composite walk reads f zero by f64 rounding is proposed as the root itself, with no arc, while the exact root stands bands inside
status: open
opened: 2026-12-14
priority: P2
cost: C
refs: [a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run, three-readers-hold-three-rules-for-a-window-at-an-end, 9241]
---

Found by SCALAR's unit `a-recorded-end-reads-its-run` (its PR's sweep), on SPLICE ground (`crates/geom-brep/src/curve_face/composite/walk.rs`).

**What.** `composite::walk`'s `near_end` answers `Meeting::End(end, run(), None)` where `prove(SIDE, Margin::sign_of(end_value(piece, at_start)))` reads `Ok(Sign::Zero)`: "`f` proved zero at the end: the end is the root". `settle` then proposes the end with `Bracket::End(t, None)`, whose `ends()` is `(t, t)` and whose `reach()` is `None`. So the meeting leaves the walk as a point with no arc, and its run is dropped.

At `f64`, `Sign::Zero` there is the metred residual rounding to zero, not a proof that the end is the root. On a shallow crossing the exact root stands well past the band from that end:
- the straight cubic `0.002` long meeting a 1 km cylinder at the sine `10⁻⁴` (`composite::test_support_end_window::straight`), at `ε = 10⁻¹²`, a span `(0, t1)` with `t1` the oracle's root (`exact_root`) plus 30 bands of arc (`t1 = 0.3699986350835138`): `cross` answers one meeting `OnSpan::End(Stop)`, its proposal's bracket `(t1, t1)`. Whether that is this arm (`reach()` `None`) or the closed arm's zero-outward arc is not yet measured: re-measure before building. The exact root is 30 bands inside the span, three times the band's escalation;
- the same at `2·10⁻¹³`, 3 and 30 bands, and at `10⁻¹²`, 3 bands: the same point answer.

The carrier between the root and the end lies within the band of the surface (30 bands along at the sine `10⁻⁴` is `3·10⁻¹⁵` across), so the end's point is ON by any reading. What is lost is where along the carrier the meeting stands: a reader that decides for every candidate (DL5.2, `crates/geom-core/README.md`) is handed none but the end.

**Where it shows.** `geom_brep::curve_face::end_meeting` reads an end's meeting with the proposal's bracket and arc as its allowance, so it returns `run = (t1, t1)`, `arc = None` here: the one point meeting that still leaves it. The other arms of `near_end` carry the run (`end_meeting`, `Meeting::Stretch`).

**What would close it.** The arm states the run it has (`run()`) as the meeting's allowance where its zero is not proved past rounding: an arc over the run (`end_meeting(end, run(), speed, …)`), keeping `None` for an end proved the root at an enclosure scalar. A row: the shallow cubic above at `10⁻¹²`, the stop 30 bands past the root, whose end meeting's allowance holds the oracle's root.

