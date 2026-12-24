---
id: main-red-the-vessels-two-lanes-part-first-at-the-axial-offsets-alignment
kind: issue
title: main red: at the nominal the vessel's two lanes first differ at the axial offset's alignment, where the row lists a sphere face's circle
status: open
opened: 2026-12-24
---

`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`,
`vessel` (slow set), fails on main at `3b07cadfb6` run alone (2026-12-24),
and with the same message on PR 9980's head:

- the first difference it reads: `f64` asks
  `topo::OffsetAxialRead::Alignment` (zero, a choice) where the box lane
  asks `geom_brep::SessionBoxRead::Reach` (positive);
- the one it lists: `geom_brep::SphereFaceRead::CircleOn` (zero, a choice)
  against the same box lane's entry.

So the lanes part earlier in the record than they did, at the same box
entry. It passed on `b004335129`, which had main of 2026-12-23 in it. Which
change moved it was not looked for. `loft_prism` in the same file is red
too and is filed:
`work/boxfinish/main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary.md`.
