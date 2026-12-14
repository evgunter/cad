---
id: first-point-frame-on-wide-interval-points-is-unmeasured
kind: issue
title: the generic first-point frame on wide interval control points is unmeasured
status: open
opened: 2026-12-14
priority: P3
cost: E
refs: [9253]
---


Filed from PR 9253, which carried out the design in `patch-bound-offset-fit-recentring-origins` ("The design (2026-12-14)"). That design names this case as not measured.

Generic code reads a rational block or span in the frame of its own first point at `T`:
- `CellBlock::points` (`geom-core/src/spline/derivative.rs`, `PointBlock::relative`), used by `stretch_pieces`;
- `HomogeneousSpan::of` (same file), behind `speed_pieces`, `speed_pieces_by_span`, `accel_pieces` and `accel_pieces_by_span`.

Both read `P₀ − P₀` as an exact zero. Every other `P_k − P₀` carries the first point's width once.

The curve side reaches this door at `Interval` from a `NurbsCurve<Interval>` whose control points are wide (`geom/src/curves/nurbs.rs`, `speed_pieces`, `accel_pieces`). No row measures how a wide first point affects those pieces' widths. Two comparisons would settle it:
- against a point frame inside the first point's enclosure;
- against a frame at another control point.

The measurement in PR 9233 ran only on `f64` bases, whose nets are point intervals, so it does not cover this. The finding would decide whether the generic door needs a second frame. It cannot affect soundness: the frame cancels in ℝ.
