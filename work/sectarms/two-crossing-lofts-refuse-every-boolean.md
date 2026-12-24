---
id: two-crossing-lofts-refuse-every-boolean
kind: issue
title: Two lofted bodies whose spline walls cross refuse every boolean: the join has no frame for a spline pair
status: open
opened: 2026-12-24
priority: P0
cost: H
branch: sectarms/two-spline-faces-one-surface
---

Two lofted cylinders crossing (two poses), a lofted cylinder through a
barrel, a barrel into a barrel (two poses) and a prism across a prism, under
union, subtract and intersect: 18 of 18 refuse on main `49fc53cc56` at 1e-9,
each with

```
GermFrameUnsupported { a_kind: Nurbs, b_kind: Nurbs, .. }
```

Joining two curved parts is everyday authoring, so the row is P0.

## Where it stops

- The glue door reads no pair of two spline walls: `pair_section::builds`
  answers false for it (`crates/geom-brep/src/pair_section.rs`), so the
  section table holds none (`glue::section_door`,
  `crates/topo/src/boolean/glue.rs`).
- A germ inside a face of each solid then falls to the straight-chord test
  (`join::face_pair_straight`, `crates/topo/src/boolean/join.rs`), which has
  no arm for the pair and refuses.
- The pair's whole reading exists and certifies every branch, but keeps none
  of their carriers: `NoCarrier::SplinePairWhole`
  (`crates/geom-brep/src/pair_section/spline_pair.rs`). The interior-loop
  guard is its only reader. A spline wall against an implicit partner keeps
  its own (`ClassCarrier::Fitted`,
  `crates/geom-brep/src/pair_section/spline_implicit/cells.rs`).

The stops behind this one are being traced.
