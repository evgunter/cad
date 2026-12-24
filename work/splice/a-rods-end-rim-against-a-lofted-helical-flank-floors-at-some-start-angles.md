---
id: a-rods-end-rim-against-a-lofted-helical-flank-floors-at-some-start-angles
kind: issue
title: A lofted helical groove that runs out through a rod's end refuses SplineCrossingUnsettled (Floor) at some start angles, from two turns up
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-thread-cannot-be-authored, teapot-wall-3-at-1e-6-floors-the-meridian-against-a-spout-wall]
---

Found by NEWVERBS's thread probe, 2026-12-23. The harness is
`crates/pncad/examples/thread_probe.rs` on branch `newverbs/thread-probe`
at fbcf956ce6, with every raw output beside it. The part is authored in
metres: a rod of radius 3 mm, a V groove of pitch 1 mm and depth 0.613 mm,
ε 1e-9, release build, debug assertions off.

## What

The tool is `loft_body` through V sections in planes that hold the axis,
16 to a turn, 0.2 mm proud of the rod. Where it leaves through the rod's
end, the subtract refuses at some start angles:
`SplineCrossingUnsettled { why: Floor }`, always a half-circle of the
rod's end rim against a flank.

| turns | refused | built | stopped before an answer |
|---|---|---|---|
| 1, out at one end | 0 | 6 of 6 | 0 |
| 2, out at one end | 3 of 5 | 1 | 1 (110 s) |
| 3, out at one end | 6 of 9 | 1 | 2 (25 s) |
| 3, out at both ends | 5 of 15 | 0 | 10 (25 or 60 s) |

In one refused pose, worked by hand, the flank crosses the rim once,
about 20° from the nearest end of that edge and at the helix's 3° slope.
So it is a transversal crossing away from any corner, and not a near
touch. Why the walk reaches its floor there was not traced.

## Done when

The refused poses in `thread_probe_cases.txt` build, or refuse for a
reason that is true of the pose.
