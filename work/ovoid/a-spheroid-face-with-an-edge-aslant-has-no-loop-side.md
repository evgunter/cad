---
id: a-spheroid-face-with-an-edge-aslant-has-no-loop-side
kind: issue
title: The side that a spheroid face's loops encode is not read where an edge is aslant
status: open
opened: 2026-12-27
priority: P1
cost: M
---

`boundary_material_sign_holding` (`crates/geom-brep/src/props/curved.rs`)
reads which side a face is on from its loops alone. On a spheroid it
carries the loops back through `Stretch::face`
(`crates/geom-brep/src/props/curved/spheroid.rs`), which takes parallels
and meridians and refuses any other edge as `KindUnbuilt`. The measure
reads such a face, by the certified quadrature, and takes its side from
the stored bit. So a face that a plane cuts aslant from a spheroid is
measured, and its bit is not held against its loops (`crates/topo/src/validate.rs:10391`).

The stretch keeps the side, so the answer is the sphere's on the carried
circles. `props/curved/spheroid/aslant.rs` carries an ellipse at
`Interval` alone, since it bounds what the carry leaves out. The sign
needs no such bound where it is definite, so the carry can be read at any
scalar for it.
