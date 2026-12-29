---
id: a-steep-planes-section-of-a-closed-spline-wall-lists-a-branch-of-no-length
kind: issue
title: A steep half space 80 degrees round a closed spline wall refuses: its section has a branch 0 m long
status: open
opened: 2026-12-26
priority: P2
---

Found by the drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`.

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.2, 0.7), tol)`. All runs are on main at `9c4e2be5cbd`, `topo::subtract(solid, partner)`.
The partner is the half space through (0, 0, 0.5) whose normal is
`(sin 1.2 · cos 80°, sin 1.2 · sin 80°, cos 1.2)`. At ε 1e-6:

`GermSectionUnbuilt { why: Refused(Unaccounted { cause: "ssi: a branch 0e0 m
long is too short at this tolerance to halve its gaps to the cubic fit's
samples" }) }`.

The same plane at 0°, 10°, 20°, 45°, 135°, 180°, 225° and 315° builds; at 90°
and 270° it refuses `PadsMeet`, another cause of that row. At 100° it loses a
branch (`a-steep-planes-section-of-a-closed-spline-wall-loses-a-branch`). Not
traced; run at 1e-6 alone.

**More poses of the refusal**, from the lane that joins a loop across the seam (PR
12075), which leaves them as they are: half spaces through (1, 0, h) with normal
(0, 1, a), for a up to about 0.01; and at ε 1e-6 a brick that leans 1.3 rad across
the seam of `straight_barrel()` cut at 0.05 and 0.55. The march refuses these
before a branch is listed.

Done when these poses build, each with its volume against a second path.
