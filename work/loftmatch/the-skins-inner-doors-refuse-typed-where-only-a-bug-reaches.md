---
id: the-skins-inner-doors-refuse-typed-where-only-a-bug-reaches
kind: issue
title: The skin refuses typed at doors that only a kernel bug reaches: a row's rebuild, a pinned strip's, a slab's, and a station's roll along its tangent
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found beside `cap-plane-refusals-end-as-typed-kernel-defects`, by inspection,
in `crates/sweep/src/skin.rs`. Each returns a typed `SkinError` for a state
that, by its own doc or by construction, no input reaches, which
`[failure.taxonomy]` row 4 makes an `unreachable!`:

- `row`, a corner's row beside a side: `NurbsCurve3::new` on that side's own
  knots, weights and count.
- `pin_strips`'s `with_point`: a curve rebuilt with one control point moved.
  Its doc says that the refusal "cannot be".
- `section_slab`: `Knots::new` on `0` and `1`, and `NurbsSurface::new` on two
  validated rows of one count.
- `SkinError::PathRollAlongTangent`: `direction_refusal` says that "only a
  carry defect reaches this arm", and its text ends in
  `KERNEL_DEFECT_ENDING`. Check this one first: the reference is off the
  tangent to rounding at `f64`, and the lane's own reading of the tangent at a
  wide `Interval` is what the arm decides on.

The two in `skin_with` and `segment_curve` stay typed: a solved weight can be
non-positive, and a segment's weight can be no point at an enclosure scalar.
