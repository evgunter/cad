---
id: the-joins-split-point-beside-a-pole-at-an-end-of-u-reads-the-wrong-axis
kind: issue
title: The join splits a side to a pole at an end of u at a point beside its far end, not at its middle
status: open
opened: 2026-12-30
priority: P3
cost: E
---

Found by reading, in PR 12352's sweep for siblings. No body is known to reach it.

`join::point_at` (`crates/mesh/src/join.rs:599`) splits a side at its middle
in the chart on a spline face. For a side with one end at a singular point it
takes the other end's `u` and the middle `v`. That is right where the singular
point is an end of `v`, as on every analytic chart. A spline chart's
collapsed side can be an end of `u` too (a loft's pinned corner). There the
point is at the far end's `u`, level with that end and not half way to the
pole.

The point is on the surface, and the pieces are held to the certificate and
the winding after the cut, so the worst is a refusal or thin pieces.

## Done when

The split reads which axis the pole is an end of, and a body that splits
such a side is a row; or it is shown that none can.
