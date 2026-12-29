---
id: a-carrier-that-runs-its-arc-twice-certifies
kind: issue
title: A trace that goes twice round its loop is fitted and certified, its carrier two laps long
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P0
cost: M
---

Nothing reads how far a section's carrier runs. The limbs prove one arc
from span to span, each beside the last, so a trace handed to `Ends::finish`
(`crates/geom-brep/src/ssi/ends.rs`) that goes round its loop twice is fitted
and certified, and its carrier is two laps long. Only the march keeps a loop
to one lap.

A row of `crates/geom-brep/src/ssi/march/closure_rows.rs` pinned it: a unit ball cut by
a flat spline wall in a circle of radius 0.3, the honest lap's states written
once and twice.

**Reached by the march, before its return was read in space.** On a wall whose
chart is a hundred times longer one way, a march could pass its seed
unanswered. At ε 1e-6, twelve such traces, six in a circle of radius 0.03 and
six in one of 0.3: eleven certified, at 2 or 3 laps, and one refused on its
tube's straddle. The march's rule for its seed (`ssi::march`'s `meeting`)
closes each of them after one lap.

**No body has been seen with it.** 52 cuts of a loft by a ball at ε 1e-6, on
main at 549f25562, the wall's chart a hundred to one and the loops' radii 0.03
and 0.3: 37 built, each loop's edges one lap long, and 15 refused.

## Closed

The certificate reads a carrier along the section it runs on (`ssi::onward`),
and one that comes past its own start by more than ε refuses
(`OneArcRefusal::ComesBack`). The row is
`a_trace_that_goes_twice_round_is_refused` now, at two laps and at three.
