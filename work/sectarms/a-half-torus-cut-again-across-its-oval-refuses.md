---
id: a-half-torus-cut-again-across-its-oval-refuses
kind: issue
title: half a torus cut again across its cut oval refuses: the planar lane reads no spiric
status: closed
opened: 2026-12-29
priority: P0
cost: M
closed: 2026-12-29
branch: sectarms/a-loop-on-a-spline-chart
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

## Closed

The planar lane asks the table whether it reads a pair, where it asked for a
spline, and a spiric is read as a spline is. A spiric against a plane is the
one pair that this admits. The rows are
`crates/sweep/tests/a_half_torus_is_cut_again_across_its_oval.rs`.

What still refused when it closed, each typed: a cut within the band of an oval's end or
touch; one some 30 zeros inside the touch, which is
`work/sectarms/a-spiric-near-a-tangency-refuses-its-whole-span.md`'s door; and
a germ along an oval of one solid alone
(`work/sectarms/a-half-torus-standing-on-a-block-refuses-its-union.md`,
`work/sectarms/a-brick-flush-on-a-seam-cut-in-one-torus-refuses-at-the-germ-frame.md`).
