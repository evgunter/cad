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

Both go through `from_first`, which reads `P₀ − P₀` as an exact zero (pinned by `a_wide_first_point_reads_its_own_term_as_an_exact_zero`). Every other `P_k − P₀` carries the first point's width once.

Two sides reach this door at `Interval` with wide control points:
- **The curve side**, from a `NurbsCurve<Interval>`: `geom/src/curves/nurbs.rs`, `speed_pieces`, `accel_pieces`.
- **The surface side**, from a `NurbsSurface<Interval>`: `geom/src/surfaces/nurbs.rs`, `NurbsSurface::pieces` calls `stretch_pieces` at generic `T`, behind `stretch_sup`, `stretch_floor` and `area_floor`.

**A first data point** (PR 9253's review) on unit-spaced nets compares the first-point door's `S_u` `sup_norm` with that of a `points_about` frame at the middle of `P₀`:
- at box width 1e-6, the ratio is 1.0001–1.0009;
- at box width 0.05, it reaches 1.85, and its minimum is 0.81.

So at wide boxes the choice matters, in both directions. No row measures it on real fixtures. Two comparisons would settle it:
- against a point frame inside the first point's enclosure;
- against a frame at another control point.

The measurement in PR 9233 ran only on `f64` bases, whose nets are point intervals, so it does not cover this. The finding would decide whether the generic door needs a second frame. It cannot affect soundness: the frame cancels in ℝ.
