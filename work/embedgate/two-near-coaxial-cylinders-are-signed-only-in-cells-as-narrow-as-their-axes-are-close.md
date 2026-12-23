---
id: two-near-coaxial-cylinders-are-signed-only-in-cells-as-narrow-as-their-axes-are-close
kind: issue
title: Two cylinders whose axes stand close are signed off each other only in cells as narrow as the axes are close, so a valid cusp and a valid corner spend the pair budget
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
branch: embedgate/near-coaxial-cylinders
---

## Finding

`sweep::all` `a_tangent_joint_on_near_concentric_carriers` extrudes a
profile of two arcs whose centres stand close: 40ε and 100ε apart at a cusp,
and 1e-2 apart at a joint that turns by about 3e-6 rad. Each body is valid,
and main builds it. On `embedgate/merge-main-3` the at-rest gate refuses
both, `Budget { Pairs }`, between the two cylinder walls `3v1` and `4v1`.

**Where the walk stops.** On cells beside the shared ruling, where the walls
are within the band of each other, so no distance clears them. Both faces
are presented, and a carrier signs neither.

**Why.** The rate at which one wall leaves the other's carrier is of the
size of the distance `d` between the axes. `Psi::rate` reads it as `w·Φ_u`
over the image's box, `w` the offset from the carrier's axis. The radius's
own part of `w` is square to `Φ_u` at every point, and a box holds the two
apart, so the reading is as wide as the cell. It decides a sign in a cell
about `d` of a radian across: 4e-8 at the cusp. `Psi::second`, which the
cusp's arm reads, loses the same term. The pair budget runs out at cells
1e-2 across at the cusp, and 5e-4 at the corner.

## Fix

`injective::about_cylinder` reads both derivatives with the radius's own
part taken out before anything is enclosed, and they are met with the box's.
The identity is in its docs. The value read is the same, and so is every
test on it.

Both cusps and both joints are embedded, each asked in about 0.1 s.

## Not read

- A pose's map, which is not the chart: such a pair reads the box as before.
- Two near-concentric spheres, near-coaxial cones, or tori about nearly one
  axis lose the same term. No body here meets one.
- `cornered` reads a corner's three second derivatives off the box.
