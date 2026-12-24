---
id: each-hole-of-a-curved-wall-is-placed-by-crossing-every-other-hole
kind: issue
title: Tier 3 places each hole of a curved wall by crossing a path with every edge of every other hole, with nothing to rule one out
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: sect/clear-loops-skipped
---


Found by the orchestrator on 2026-12-24, timing the part that SECT's
latency fork turns on. The code is INSIDE's and REACHHOLD's
(`crates/topo/src/contain.rs`) and ONECOPY's reading of regions
(`crates/topo/src/one_region.rs`, `ruled_region.rs`, `region.rs`); SECT
builds it, since it is a third of an ordinary boolean.

## Measured

A cylinder of radius 0.5 united with one body that carries n pins of radius
0.2 through it, so 2n fitted loops on the wall. Callgrind, one thread, on
`sect/fitted-spans` at `a3562ee921e` (10⁹ instructions):

| pins | whole process | `contain::ruled_face_containment` |
|---|---|---|
| 3 | 23.6 | 2.8 |
| 10 | 100.7 (8.5 s) | 33.4 |

The count grows about twelvefold where the loops grow a little over threefold,
which is their square. It is reached from
`validate::tier3_local_checks_marked` → `one_region::door_side` →
`contain::cycle_side`, and nearly all of it is
`region::meetings` → `OnSurface::meet` → `curve_face::cross::cross`: the path
from a hole's vertex is crossed exactly with each edge of each loop kept.

## Done when

An edge that a certified box, or a certified window in the wall's chart,
shows to be clear of the path is never crossed exactly; the answer, its
refusals and its records are what they were; and the ten-pin part's row above
grows with the loops and no faster in practice. Every caller of the same
region walk is named (`point_in_face`, `point_in_solid`, tier 3), with which
of them gain. A spline's control hull is such a box, and so may be what the
edge's certificate already holds: look for one that exists before building
one.
