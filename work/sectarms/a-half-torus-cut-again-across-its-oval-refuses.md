---
id: a-half-torus-cut-again-across-its-oval-refuses
kind: issue
title: half a torus cut again across its cut oval refuses: the planar lane reads no spiric
status: open
opened: 2026-12-29
priority: P0
cost: M
---

A torus (R 2, r 1 about `y`) cut by the plane `x = 0.5`, through its hole,
leaves two exact ovals (`Curve3::Spiric`) round the flat faces of each
half. The half at `x > 0.5` cut again level at `y = 0.3`, on main at
`8fec954095c`, ε 1e-9: the difference and the common part both refuse
`EdgeCarrierUnsupported { site: PlanarCrossing }`. The same cut of the
uncut torus builds.

**Cause.** The planar lane (`examine_pair`,
`crates/topo/src/boolean/reduce.rs`) read a spline against a plane face by
the curve × face table and refused a spiric before asking it, though the
table has a built door for the pair (`Door::SpiricPlane`,
`crates/geom-brep/src/curve_face/spiric_plane.rs`).

This is the producer that
`work/reachhold/spiric-operand-edges-reopen-with-their-first-producer.md`
waits on, for its plane lane.
