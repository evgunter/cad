---
id: readers-still-normalize-or-measure-a-frames-axes-the-frame-holds-as-its-rotation
kind: issue
title: Ten readers still normalize or measure a frame's axis, which the frame holds unit as its rotation
status: open
opened: 2026-12-18
---


Found by PR 9031's review (Style 1). PR 9031 deletes `Frame::square`, so a
frame is read as the rotation it holds and its axes are unit by the type
(`Frame::axis_unit` is the axis as a witness). These readers still
normalize, or take the length of, an axis the frame already holds:

- `crates/geom/src/cover.rs:904` (`frame.axis().norm()`), `:1580`
  (`frame.axis().direction_and_length()`), `:1863`
  (`frame.u_ref().direction_and_length()`);
- `crates/geom-brep/src/curve_pair/on_surface.rs:823`
  (`f.v_ref().normalize()`);
- `crates/sweep/src/blend/battery.rs:3183` (`frame.axis().normalize()`),
  `:3204` (`plane.axis().normalize()`);
- `crates/topo/src/offset_axial.rs:2953` (`k.axis().normalize()`);
- `crates/topo/src/boolean/ops/interior_cuts.rs:323`
  (`frame.axis().normalize()`);
- `crates/topo/src/boolean/slit.rs:3489` (`conic.axis().normalize()`);
- `crates/topo/src/boolean/section_cert.rs:969`
  (`frame.axis().normalize()`).

Each is a second normalization of a unit vector: it moves the axis by
rounding, and at `Interval` it widens the enclosure. None is wrong in
value. PR 9031's own sweep looked for `dot(..) − 1` and `norm() − 1`,
which this shape does not match, so they were not in its scope. They sit
in GEOM, GERM, BLEND and TOPO territory; each wants the frame's own axis
(`axis_unit()` where a witness is needed), and the `norm()` and
`direction_and_length` sites read 1 and the axis.
