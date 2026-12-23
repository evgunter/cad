---
id: one-fact-held-twice-a-raw-scalar-beside-its-size
kind: issue
title: One fact held in two fields: a raw scalar beside the Size it was minted into
status: open
opened: 2026-12-03
priority: P3
cost: E
---


Filed by GERM's `[sizes]` S5 lane (`germ/sizes-s5`, PR 8072 review).

## Measured

S5 gave several holders the `Size` a circle now takes beside the raw
`T` they already held, so one fact is stored twice and the two can be
read apart (a reader of the `T` reads no type that it is a size):

- `topo::rim_wedge::Rim` (`crates/topo/src/rim_wedge.rs:63`): `radius:
  T` beside `size: Size<T>`.
- `geom_brep::pair_section::CylinderTorusPose`
  (`crates/geom-brep/src/pair_section/torus.rs:833`): `radius: T`
  beside `radius_size: Size<T>`.
- `geom_brep::pair_section::CylinderCylinderPose`
  (`crates/geom-brep/src/pair_section/cylinders.rs:196`): `radii: [T;
  2]` beside `sizes: [Size<T>; 2]`.
- `sweep::revolve::axis::VertexClass`
  (`crates/sweep/src/revolve/axis.rs:403`): `r: T` beside `radius:
  Result<Radius<T>, Decided>`.
- `topo::ring_path::Quadric::Sphere` (`crates/topo/src/ring_path.rs:107`):
  `radius: T` beside `size: Size<T>`.

## The fix's shape

Hold the `Size` (or the witness) alone and read its scalar through
`get()` where a reader needs the number; where the raw field carries
something the size does not (a sign, a side), name that fact in its
own field.

