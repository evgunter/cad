---
id: a-cone-close-to-a-threads-axis-winds-its-cut-past-a-turn
kind: issue
title: A cone within about 40 degrees of a thread's axis is refused, since its cut of a flank winds more than a turn
status: parked
opened: 2027-01-02
priority: P1
cost: M
blocked_on: [a-screw-wall-meets-a-cone-on-its-axis]
refs: [projected-period-gate-stands-in-for-a-winding-bound-a-spline-carrier-has-none]
---

A cone about a thread's axis cuts a flank in a spiral. The closer the cone
lies to the axis, the farther the spiral winds. On the steeper flank of an
ISO 60 degree profile it sweeps `0.541/k + 0.3125` turns, with `k` the tangent
of the cone's half-angle (computed from the section, not run in the kernel):

| half-angle from the axis | 60 | 45 | 38.2 | 30 |
|---|---|---|---|---|
| turns | 0.63 | 0.85 | 1.00 | 1.25 |

The spiral's image on the cone is a `Pcurve::Projected`, and
`crates/geom-brep/src/pcurve_cache/projected.rs` refuses one that sweeps more
than a turn (`AzimuthPeriodExceeded`). So
`a-screw-wall-meets-a-cone-on-its-axis` refuses such a cone by name. A 45
degree chamfer and a countersink of 90 or 120 degrees are served. A
countersink of 60 degrees, which a centre drill leaves, and a chamfer of 30
degrees from the axis are not.

## Two ways

- **A bound on the winding in place of the gate**, which is the row in `refs`.
  It serves every projected image, and adds nothing to the body.
- **The spiral cut in two edges.** It adds a vertex that no geometry asks for,
  and a cut near such a vertex may refuse.

The first is the lean.

## Done when

A tapped plate with a 60 degree countersink is cut, with its volume in closed
form, in both hands.
