---
id: a-circle-edge-on-the-lofted-leafs-spline-face-stalls-with-its-low-end-at-zero
kind: issue
title: A circle edge of the tour's lofted leaf stalls at the band against a spline face, its distance from below reading zero
status: open
opened: 2026-12-23
priority: P1
cost: H
---

Found by the rest ask as wired on `embed/rest-ask-wired`
(`crates/topo/src/clearance/part_distance.rs`, `ask`), over the tour: the
body refuses `BandGap` with the ask and is embedded without it, so the
wiring waits on it.

**The body.** `lily_leaf_a` (`demos/tour/src/lily.rs:1685`), the lofted
leaf that tapers and twists.

**What is read.** One of its circle edges against a spline face it meets
at both ends. The rest stalls with its low end at 0, and the nearest pair
found is 1.1e-8 apart, which is where a head ends. Both heads stopped
before the edge's far end.

**What is not known.** Whether the heads are at the edge's true leave, or
short of it. A spline face has no signed form
(`part_distance.rs`, `signed_forms`), so a head there is decided by the
vertex, the boundary edges and the piece's middle alone, and a rest by its
cells alone: either could be the stop. No closed form was taken. The edge
is on the face's own carrier if the loft's section is, in which case the
low end can part only through the trim.

**What may answer it.** `embed/head-on-any-carrier`, which reads a head's
surface stratum on a carrier with no signed form. Ask this body again once
its lane reports, before building anything here.
