---
id: a-rims-tilt-off-its-cylinder-is-read-as-one-less-a-cosine-and-rounds-at-the-rims-radius
kind: issue
title: A cylinder rim's tilt reads 1 − |n·â| levered by the rim, so a rim of 2.5 km or more escalates at 1e-12 on its own rounding
status: open
opened: 2026-12-24
priority: P4
cost: E
---


Found by `nearpoint/cylinder-axis` (2026-12-24), reading the strip
records of `a_cylinder_face_reads_no_datum_at_a_lever.rs` at an ε of
`1e-12`.

## What

`cylinder_boundary` (`crates/geom-brep/src/props/curved.rs`) decides
`geom_brep::CylinderFaceRead::CircleTilt` on `1 − |n·â|` levered by the
rim's extent. For a rim square to the axis that is a difference of two
ones, so it reads the rounding of the dot product, an ulp or two, times
the radius:

- at `f64` a turned rim of 12.5 km reads `−2.8e-12` and escalates;
- at the interval scalar a turned rim of 2.5 km reads
  `[−2.2e-12, 1.1e-12]` and escalates, and one of 1 km would read about
  `[−9e-13, 5e-13]`, just inside.

Both radii are past D4's 1 km box, so no body in the box is known to
refuse for it.

## Cure

Read `1 − |cos θ|` as `|n × â|²/(1 + |n·â|)`, which is second order in
the tilt and keeps its own digits. The cone's circle premise may read
its tilt the same way; look.
