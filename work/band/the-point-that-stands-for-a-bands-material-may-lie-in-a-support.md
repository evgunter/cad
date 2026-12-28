---
id: the-point-that-stands-for-a-bands-material-may-lie-in-a-support
kind: issue
title: The point read for a band's added material can lie inside a support that bulges into the wedge
status: open
opened: 2026-12-28
priority: P3
cost: M
---

**What it is.** `Station::within` (`crates/sweep/src/blend/reach.rs`) gives
`added_points` one point of the material that a concave band adds: half way
from the edge to the ball along the line to its centre, or for a chamfer
the mean of the edge's point and the two feet. Where a support bulges into
the wedge that point can lie inside the support. For a ball of radius 1 on
a plane, touching, with a fillet of 0.3: the centre stands at (1.095, 0.3)
from the touch, the point at (0.40, 0.11), which is 0.977 from the ball's
centre.

**What it could cost.** The point decides whether another piece of the body
holds the band's material whole, read where no face of that piece meets the
reach. Such a piece would have to hold the walls of the wedge too, and so
overlap the blended piece already. So no valid body is known on which the
answer is wrong; the function's own statement is.

**What would close it.** A point of the band's face between its feet, or one
just inside it: that lies between the supports at every size the battery
admits.

Read, not run, while the coaxial arms took main's pieces (PR 10369).
