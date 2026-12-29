---
id: three-readings-of-a-spline-edge-are-still-taken-afresh-for-each-ask
kind: issue
title: Two readings of a spline edge are still taken afresh for each ask: the touch gate's cover and a periodic spline's cover
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

PR 9880 keeps what an embedding question reads of a spline edge: its
chart image's pieces (`geom_brep::HeldRow`) and its cover
(`geom::Curve3::nearest_over`), for each lift of a face. Read off the
code, two readings of the same kind are left, neither timed:

- **The boolean's touch gate.** `arc_clear_of_ball`
  (`crates/topo/src/boolean/carrier_touch.rs`) asks
  `containment::arc_distance_floor`, which builds the arc's cover again
  for each point. It runs at the body's own scalar on the stored
  carrier, and what PR 9880 keeps is an `Interval` edge lifted for one
  question, so the gate needs a lift of its own, or a cover its caller
  carries.
- **A periodic spline.** `Curve3::with_span_memo` hands a
  `Curve3::Periodic` back as it is, and `nearest_over` takes its cover
  afresh. A boolean's closed section is a clamped `Nurbs` and is kept; no
  built body with a periodic edge has been asked.

Two more are kept since: a plane face's image of a curved edge, the dear one
(`a-plane-faces-image-of-a-curved-edge-is-derived-again-at-every-presentation`),
and a closed edge's two ends, which `ChartCurve::deck` reads through its
`HeldRow` (PR 12091).

## What would close it

Time each on a body that reaches it, and keep the ones that cost
something.
