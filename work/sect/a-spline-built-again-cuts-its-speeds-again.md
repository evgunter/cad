---
id: a-spline-built-again-cuts-its-speeds-again
kind: issue
title: A spline built again on the same net cuts its speeds again: a chord's run-back copies on a cone, a loop's two openings on a ball
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Counted by the fix pass of `a-nets-speed-table-is-rebuilt-on-every-ask`
(2026-12-24).

## What

A `NurbsCurve3` holds its speeds by knot span, for itself and its clones,
at one scalar. Another curve value on the same knots, weights and control
points has cells of its own, and cuts each span again. Every cut of one
operation was keyed by what it read, on every thread. Costs are
callgrind's, `--release`, at `8f10e18f97`: 0.16 × 10⁶ instructions a cut
at `f64` and 0.78 × 10⁶ at `Interval`.

| | cuts | again | 10⁹ instructions again | of |
|---|---|---|---|---|
| ball ∪ rod, `f64` | 6,264 | 1,782 | 0.28 | 26.0 |
| ball ∪ rod, `Interval` | 1,994 | 0 | 0 | |
| cone ∪ rod, `f64` | 18,810 | 14,630 | 2.4 | 52.4 |
| cone ∪ rod, `Interval` | 6,270 | 2,090 | 1.6 | |

Who builds the second value:

- **A chord run back, on the cone**: all 14,630 and 2,090. The section is
  two nets of 1,045 spans, so four with their run-back ones, and the
  operation cuts 18 nets at `f64` and 6 at `Interval`. `chord_join::run_back`
  (`crates/topo/src/chord_join.rs`) calls `Curve3::reversed` for each chord
  that starts at its segment's other half, and each call is a new net.
  Certification's check 2 (`certify.rs`, `CertifyRead::NurbsSpanMeter`)
  reads its floor whole, at `f64`, and `quad_lane::length_bound` its
  greatest speed at `Interval`.
- **A loop's base opening beside its two-turn one**: 1,494 on the ball,
  0.23 × 10⁹. The first turn's spans are the same windows but at the two
  ends, and each opening holds its own cells.
- **A view's windows at its two ends**: 288 on the ball, 0.05 × 10⁹. They
  are the view's own, and the view is built anew for each certification
  (`an-edge-on-a-loop-builds-its-clamped-view-again-at-every-certification`).

Two readers of the same kind cost nothing on these poses:

- `contact::net_pieces` (`crates/geom-brep/src/contact.rs`) builds the
  row of a spline wall as a new curve for each ask (`Posed::row_curve`)
  and reads every span of it through `RowSpans::of`. No wall here is a
  spline, so it is not asked. On an edge along a spline wall it is a table
  over the whole row at each ask, and it is not measured.
- `held_brackets()` of an `f64` view: its bracketed net has cells of its
  own, which go with the view. No view's is asked here.

## Ways

- For the cone, the section curve can hold its run-back spec, as a loop
  holds its turned openings (`geom::PeriodicNurbs3`), or a
  `NurbsCurve3` its own run-back net.
- For the ball, the base opening can take the two-turn one's cells
  (`NurbsCurve3::sharing_speeds`), which it would have to do where its
  speeds are first read, since a loop's maps are made at scalars that
  compare nothing.
