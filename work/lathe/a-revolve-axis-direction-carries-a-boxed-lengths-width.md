---
id: a-revolve-axis-direction-carries-a-boxed-lengths-width
kind: issue
title: A revolve axis whose direction is fixed but whose length is boxed stores its direction as wide as the length's box: the axis is normalized by its boxed length
status: open
opened: 2026-12-20
priority: P2
cost: E
refs: [a-boxed-vector-extrusions-walls-carry-the-vectors-width]
---


Found by the class sweep of BOXFINISH's `boxfinish/boxed-vector-walls`,
which fixed the same shape on the extrude's vector arm. Found by
reading, not measured.

`crates/sweep/src/revolve/axis.rs` `AxisFrame::sketch_direction`: the
user's `RevolveAxis::dir` is any definitely nonzero `Vec2`, normalized
by `UnitVec3::new(in_plane, REVOLVE_AXIS_DIRECTION, band)`, a division
by its length. Over a box on that length alone (`dir = (0, [0.95,
1.05])`) the truth is fixed, the `y` axis, but the division reads the
box twice, so at `Sym<Interval>` the stored axis carries about the
box's width in its `y` component, as the extrude's walls did along
`(0, 0, [0.95, 1.05])` (0.40 wide there). Every frame the revolve
places off that direction (its walls' axes, latitudes' frames, the far
station) inherits it. No row in
`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs` boxes the
axis's length; its revolve rows write `dir` as literals.

What closes it: a row that boxes the axis's length and asserts the
stored axis exact, and the direction decided without dividing by that
length where the truth does not need it.
