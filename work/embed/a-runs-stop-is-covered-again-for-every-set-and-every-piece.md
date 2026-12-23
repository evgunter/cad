---
id: a-runs-stop-is-covered-again-for-every-set-and-every-piece
kind: issue
title: A trim edge is covered again for every set a face's placement runs to it, which is most of a rest's time beside a spline
status: open
opened: 2026-12-23
priority: P0
cost: E
branch: embed/a-stops-start-is-kept
---

**Why P0** (EMBED orchestrator, 2026-12-23): the rest ask's bar on the tour
waits on it, and valid bodies' refusals wait on the rest ask.

**Review tier: single, style, letter S** (EMBED orchestrator, 2026-12-23,
before any draw): no bracket moves, so what is reviewed is where the kept
thing lives and that it cannot go stale.

**What happened.** `clears_every_stop` (`crates/topo/src/cell_region.rs`) made
a new near run for each set and each stop, and each run covered the stop's
whole edge again, and the piece the set is read about again, though neither
changes. A spline's cover reads every one of its spans. The sets of one rest,
and of one head, are asked of the same stops tens of times.

**Measured** with the rest ask wired (`embed/rest-ask-scratch`, f64, opt level
1), over the slow rests that clear:

| Rest | Seconds | Runs to a spline stop | Runs to other stops |
|---|---|---|---|
| Circle on its own cylinder, two splines in the trim (12) | 3.2 to 6.6 | 80 to 160, 92 to 96% of the time | 600 to 840, 0.1 s |
| Spline on a cylinder, the same faces (11) | 4.5 to 7.3 | 42 to 82, 35 to 42% | 272 to 472, 1.6 to 2.7 s |
| Circle on its own torus, one spline in the trim (1) | 5.7 | 44, 5.1 s | 408, 0.1 s |

In the second line the piece is the spline, covered again for every stop.

**Mended.** A near run's start, what it reads of an edge before it is read
against anything, is a value of its own (`geom_brep::RunStart`). It is read
off the edge alone. `LiftedArc` holds it beside the carrier and the span it is
of, made at the first run that asks, for a stop's edge and for a set's piece
alike. There is no key and no lookup, and nothing changes the edge under it,
so it cannot go stale.
