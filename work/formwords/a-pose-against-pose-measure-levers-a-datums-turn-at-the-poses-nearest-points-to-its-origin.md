---
id: a-pose-against-pose-measure-levers-a-datums-turn-at-the-poses-nearest-points-to-its-origin
kind: issue
title: A measure between two poses levers a datum's turn at each pose's nearest point to the datum's origin, not where the measure uses the turn
status: closed
opened: 2026-12-01
closed: 2026-12-01
priority: P2
cost: M
branch: formwords/measure-reach-where-read
---


Found by review of the fix for
`a-datum-readers-reach-counts-the-datums-origin-twice`. Also present on
main before that fix, where each pose was read by its foot from the
space's origin.

A measure decides each datum chart its pose references read over the
farthest of its cells' reach and its poses' distances from the datum's
origin (`crates/editor-core/src/eval/wire.rs` `wire_measure`, the
`reach` closure near line 2806, through
`crates/editor-core/src/mate/solve.rs` `distance_from`, near line 1290).
A pose's distance from that origin is the distance to its nearest point.
A pose-against-pose measure does not use the turn there. It uses the
turn where the two poses come closest, or along their whole extent.

Example: the datum's `x` axis through its origin `o`, measured against an
axis through `(L, 1, 0)` with direction `(1, 0, ε′)`. A tilt `δ` of the
datum's turn moves the measured distance by about `δ·L`, but the reach
handed is about `1`. With `L` large, the measure lands inside the band
it should refuse in, on the conditioning side.

Class: a pose's nearest point to `o` is not where a pose-against-pose
measure uses the turn. The fix should bound the reach by where the
measure reads each pose, for example the closest-approach points of two
axes, or decide over the session box where the extent is unbounded.

**Closed (formwords/measure-reach-where-read), with a correction.** The
example above cannot be reached. Every pose that reads a datum is
evaluated (`pose::eval_posed`), not read directly off a cell, so its
measure carrier holds no face reach (`Carrier::Pose { reach: None }`,
`crates/editor-core/src/eval/wire.rs` `wire_measure`).

- **Axis against axis** refuses wherever either axis is read off no face
  (`NO_LEVER`, `crates/editor-core/src/eval/measure.rs` `pose_distance`).
  So a datum's axis against any axis is refused, and so are two
  parallel axes, whose closest approach is a whole line.
- **Angle** reads faces and line edges only, and refuses any pose
  (measure.rs `angle`).
- **Plane against plane, and axis against plane, as poses** are
  unsupported.

What a measure can read through a datum is a point against a point, an
axis, a plane or a face: `distance`, and `gap` with a plane pose. It
uses the turn at the point, and at the point's foot on an axis or plane
pose. Projection onto a line or a plane moves no two points apart, so
that foot stands within `|p − o| + dist(o, pose)` of the datum's origin
`o`.

The residual defect: the reach took the farther of the two terms, which
understates the foot's distance by up to `√2`. It now adds the farthest
point and the farthest axis or plane pose (`wire_measure`'s `reach`).

Row: `datum_carriage::a_measure_from_a_point_to_a_datums_plane_is_levered_at_its_foot`.
A cube stands `S` out along the `y` of a datum flush on a cap, and its
corner is measured against the datum's `yz` slid `S`, so the foot stands
`√2·S` out. Every arm lies on the conditioning side.
- At a tilt between the band over the farther term and the band over
  the foot, the measure refuses naming the datum.
- Past the band it builds, and reads the corner's distance from the
  plane within `ε`.
- It is red at `ε` 1e-6, 1e-9 and 1e-12 with the farther term (main's
  code), and green with the sum.
