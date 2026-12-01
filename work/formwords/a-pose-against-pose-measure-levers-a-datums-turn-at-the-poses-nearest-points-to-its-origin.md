---
id: a-pose-against-pose-measure-levers-a-datums-turn-at-the-poses-nearest-points-to-its-origin
kind: issue
title: A measure between two poses levers a datum's turn at each pose's nearest point to the datum's origin, not where the measure uses the turn
status: open
opened: 2026-12-01
priority: P2
cost: M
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
