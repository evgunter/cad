---
id: a-march-over-its-seed-goes-round-again
kind: issue
title: A rod through a leaning loft is refused, its section traced several times round
status: closed
opened: 2026-12-25
closed: 2026-12-25
---

**Finding.** `march` (`crates/geom-brep/src/ssi/march.rs`) read a trace as
back at its seed where the seed was nearer than the step's length in
metres, with the distance measured through the chart's scales
(`LocalSystem::coordinate_scale`). On an oblique chart those read several
times the true distance, so a step over the seed could have both its ends
too far off, and the trace went round again until a sample fell close
enough. The carrier fitted through it ran the loop as often, and certified.

- `topo`'s `a_loop_beside_an_open_branch_is_not_cleared_by_an_event` minted
  such a loop on main at `ded4864b58`: five laps, 6331 spans, passing its own
  start at `t = 0.2`, `0.4`, `0.6` and `0.8`. The row counts components, so it
  was green.
- The same hill from other seeds and on sheared or stretched charts: two to
  nineteen laps, or none closed within 60,000 steps.
- The other way, any strand within a step of the seed was read as a return:
  one that runs back past it refused as a `SelfCrossingLocus`, and one that
  runs on past it closed the loop by a chord across to it, after one of its
  two turns.

**What it did to a body.** Honest rods were refused. A rod through both
spline walls of a loft that leans along them, 48 poses leaning 2 to 16 a unit
of height, at ε = 1e-9: 22 refused, 21 of them at the boolean's own
`RingWinding` check, on loops of 2 to 15 laps or a spent step budget. No body
finished with a wrong volume. With the fix all 48 build at their closed-form
volumes.

**Closed by** `ssi::march`'s `meeting`: the return is read where the trace
crosses the plane through the seed square to its own direction, settled onto
the locus, and measured in space. `ssi::march::closure_rows` holds it.
What is left at ε = 1e-6 is
`a-loop-on-an-oblique-chart-refuses-its-tube-at-a-coarse-eps`.
