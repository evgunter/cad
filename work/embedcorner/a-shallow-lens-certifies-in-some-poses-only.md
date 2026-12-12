---
id: a-shallow-lens-certifies-in-some-poses-only
kind: issue
title: A plane touching a bore's rim at a shallow tilt (0.02) is read in two of its four poses: turned or mirrored, the lens half refuses Edge Departure
status: open
opened: 2026-12-04
priority: P3
cost: M
---


## Finding

Found by review A of PR 8188 (`review/lens-second-order.md` on
`embedcorner/review-lens-second-order-a`, NOTE-1; probe `probe_lens_tilts`). The
bore-rim lens half was split at tilt `t = 0.02` and asked in the program's four
poses:
- as built and a hundred units out, it is `Embedded`;
- turned and mirrored, it refuses typed `Uncertified { Edge, Departure }`,
  after about 400 discharges;
- this holds in both azimuths (0.3 and 2.0) and under both normals.

At `t = 0.2` all four poses are `Embedded`. Before PR 8188 all four refused, so
this is not a regression. It is completeness only: every pose that answers is
right.

## Evidence

Review A's `probe_lens_tilts` (crates/sweep/tests on the review branch): the
tube split by `topo::test_support::split_plane` through the rim point, leaning
0.02 off `ŷ`, each half `finished` and asked through `embedded` in the four
poses.

## What a fix needs

A trace of the turned pose's refusing pair. The likely causes are the lens
reading's band edge, where the sagitta at the tie's arm is near the escalation
and the pose's rounding moves it across, and `lens_runs`' whole pieces (64, never
halved), which a shallow lens's run may need finer. A row pinning the band edge
in the poses comes with it.
