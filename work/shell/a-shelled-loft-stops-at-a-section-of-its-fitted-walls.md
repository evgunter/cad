---
id: a-shelled-loft-stops-at-a-section-of-its-fitted-walls
kind: issue
title: A loft whose walls all fit still does not shell: it stops at a section of the fitted walls, at a seam or at a cap's rim
status: open
opened: 2026-12-23
---


Measured by SCALAR's unit on reached caps (`topo::shell`, default ε 1e-9,
release build). Both poses are lofts of degree 1 between two squares of
side 2 m at `z = 0` and `z = 1`, and every wall's offset fit certifies at
a work factor of 1, so neither is a cap:

- **At a cap's rim.** The top square turned by 0.45 rad, shelled at
  0.05 m: `Face { face: 1v1, error: EdgeSection { edge: 12v1, kind: Plane,
  other_kind: Approx, verdict: FromMiddle(FootPointInconclusive { t: NaN,
  last_distance: 0.05 }) } }`, after about a minute. The same square turned
  by 0.4 gets through to tier 3. A `t` of NaN and a distance of the whole
  offset look like a foot that never started.
- **At a wall–wall seam.** The top square's side `x = 1` skewed to run from
  `(1.3, -1)` to `(0.7, 1)`, shelled at 0.3 m: `Face { face: 5v1, error:
  EdgeSection { edge: 8v1, kind: Approx, other_kind: Approx, verdict:
  FromMiddle(PairBoundaryUnresolved { pieces: 262144, cause: Unresolved })
  } }`.

Lofts whose walls fit only at a work factor of 2 stop the same two ways.
Measured again on 2026-12-24, on a main that measures a fitted face's volume,
all shelled at 0.05 m: the square turned by 0.5 at ε 1e-9, and by 0.3 at
ε 1.3e-10, stop at the foot that never starts, both at a factor of 2. Turned
by 0.6 at ε 1e-9 it builds there, in 400 s. So the stop goes by the pose and
not by the size of the twist.
