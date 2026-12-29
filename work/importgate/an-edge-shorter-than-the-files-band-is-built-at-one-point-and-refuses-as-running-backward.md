---
id: an-edge-shorter-than-the-files-band-is-built-at-one-point-and-refuses-as-running-backward
kind: issue
title: step-import: an edge between two faces the file band joins is built with both ends at one point, and refuses as a line running backward
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found on `low_cost_robot/gripper_trigger.step` (committed in the wild
corpus) once its tangency at `#393` was built (PR 10467) and its sections
were past `#351` (PR 10265). At its declared ε_in of 1e-5 m it refuses at
the run ε 1e-9 and 1.37e-12:

> entity #422: a LINE edge whose end projects at or before its start

The printed edge does run forward. It is 4.97e-8 m long and stands between
two parallel planes, `#769` (z = -11.8928043461 mm) and `#764`
(z = -11.8927546277 mm), which are 4.97e-8 m apart: 200 times nearer than
ε_in. Its two vertices are built at the same point, bit for bit, both at the
height of `#764`. That the snap has made the two planes one is read from
those points and was not traced.

So the file states a step finer than the uncertainty it declares. A smaller
ε_in reads the planes apart, but whether the file then imports was not
tried.

## What would close it

The edge goes with the step it bounds, or the refusal says what happened:
the two ends come to one point because the faces at them read as one at the
file's band, with a smaller ε_in as the way on. The present text
(`crates/step-import/src/geometry.rs`, `endpoint_params`) sends a reader to
the direction of a line that is right.

## A step between two bores (2026-12-26)

A body of ours reaches it too: two rings stacked, their bores 3.7285 mm and
3.7202 mm in radius. Exported with a stated uncertainty of 1e-5 m, the file's
band reads the two bores as one cylinder, and the seam of the flat step between
them is built 3.5e-18 m long:

> assembling entity #99: the minted edge's description does not certify: the
> stored parameter interval is not shown to run forward

At 1e-6 and at the run's 1e-9 the same body comes back. Import refused it
before at the circle the two walls then share
(`two-bands-of-one-round-wall-refuse-at-the-circle-between-them`).
