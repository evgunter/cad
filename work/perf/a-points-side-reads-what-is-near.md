---
id: a-points-side-reads-what-is-near
kind: unit
title: a question about one point reads every face of the solid
status: dispatched
opened: 2026-12-24
priority: P0
cost: H
branch: perf/a-points-side-reads-what-is-near
parent: a-chain-of-cuts-re-checks-the-whole-body-at-every-cut
---

One more through-hole in a plate asks 8 questions "is this point inside
that solid": two section polygons, each read from both operands, each by
its two loops. Every one read every face, to size its ray, to ask whether
the point is on it, and to cross it.

Measured with callgrind on main `57c4f8391`, one thread, assertions off:
at 99 holes the 8 questions are 362M of the cut's 2,452M instructions,
15%, and they grow linearly with the holes.

A finished body now holds its faces' boxes and the reach of all of them
(`crates/topo/src/face_boxes.rs`, `HeldBoxes`), made when a search first
asks. The boolean's crossing sweep and its point-in-solid questions start
there. A question reads the faces whose box holds its point, the rings of
such a face whose box does, and the faces that its rays meet.
