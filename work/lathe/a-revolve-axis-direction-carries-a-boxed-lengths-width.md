---
id: a-revolve-axis-direction-carries-a-boxed-lengths-width
kind: issue
title: A revolve axis whose direction is fixed but whose length is boxed stores its direction as wide as the length's box: the axis is normalized by its boxed length
status: open
opened: 2026-12-20
priority: P2
cost: E
refs: [a-boxed-vector-extrusions-walls-carry-the-vectors-width, a-sliver-join-over-a-box-carries-an-invalid-margin]
---


Found by the class sweep of BOXFINISH's `boxfinish/boxed-vector-walls`
(PR 9690), which fixed the same shape on the extrude's vector arm.
Measured by that PR's reviewer.

`crates/sweep/src/revolve/axis.rs` `AxisFrame::sketch_direction`: the
user's `RevolveAxis::dir` is any definitely nonzero `Vec2`, normalized
by `UnitVec3::new(in_plane, REVOLVE_AXIS_DIRECTION, band)`, a division
by its length. Over a box on that length alone the truth is fixed, but
the division reads the box twice. With `dir = (0, [0.95, 1.05])` at
`Sym<Interval>`, a revolve does not build at all:

- a quarter turn refuses `SliverJoin { rung: Span, predicate:
  "contact_touch", margin: Invalid }` (the margin's own row:
  `a-sliver-join-over-a-box-carries-an-invalid-margin`);
- a full turn refuses `DescriptionUncertified … carrier_endpoint_end`,
  over `[0, 0.350]`;
- the literal `dir = (0, 1.05)` builds, and its stored axis is exact.

No row in `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`
boxes the axis's length; its revolve rows write `dir` as literals.

What closes it: first, a row in which a revolve over a boxed axis length
builds. Then that row asserts the stored axis exact, with the direction
decided without dividing by the boxed length where the truth does not
need it.
