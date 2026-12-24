---
id: two-elliptic-cylinder-faces-are-not-read-as-one-surface
kind: issue
title: Two elliptic cylinder faces are not read as one surface
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`carrier_eq` (`crates/geom-brep/src/carrier_eq.rs`) has no rung for an
elliptic cylinder: `face_carrier_desc` answers `None`. So two such faces
that lie on one surface are not declared coincident, glued or merged.

The rung compares the quadratic form of the section
(`uuᵀ/a² + vvᵀ/b²`, with the two axis lines and their tilt over the
consumed extent), and not the two frames and their semi-axes. On a nearly
round section the axes' directions mean nothing, and two mints of one wall
may differ in them by any angle. `geom_brep`'s conic reading
(`Conic::pairing_gap`) already compares two ellipses so, by the distance
between them.

## Done when

Two mints of one wall read as one carrier at a difference of semi-axes from
zero up to a metre, their frames turned by a quarter turn and by a half, and
one shifted by more than ε does not.
