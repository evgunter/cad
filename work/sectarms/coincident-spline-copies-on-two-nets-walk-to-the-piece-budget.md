---
id: coincident-spline-copies-on-two-nets-walk-to-the-piece-budget
kind: issue
title: Two coincident splines on different nets (reversed, or with a knot inserted) walk to the piece budget and are not read as one run
status: closed
opened: 2026-12-22
priority: P1
cost: M
refs: [a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory]
closed: 2026-12-29
---

C5 (`crates/geom-brep/README.md`) states that "a shared run is one curve
over both spans". The curve-pair walk reads that of two splines on one
basis, by their control points (`curve_pair/walk.rs`, `one_spline_run`). Two
splines that trace one curve on different nets, a copy reversed or with a
knot inserted, compare unequal there. No piece of such a pair clears, so
the walk halves the overlap until `geom_core::bisect::PIECE_BUDGET` (4,096
pieces) and refuses `Unsettled::Exhausted`, whatever meetings it had found
beside it. `census::curved::meetings_of` then reports the first interior
meeting as a crossing (`EdgeEdgeCross`), not the overlap C5 names.

Measured on a straight degree-1 rail against its copy, before the net was
read (2026-12-22, opt 1, one run each): the two-net pair takes the same
route, and was not itself timed.

| rail | walk | time | memory |
|---|---|---|---|
| `f64` | 4,096 pieces, exhausted | 32 ms | none |
| `Sym<Interval>`, nothing boxed | 4,096 pieces, exhausted | 10 to 17 s | +0.5 to 0.7 GB |
| `Sym<Interval>`, one end boxed `± 0.01` m | 4,096 pieces, exhausted, no interior meeting found | 16 s | 1.2 GB |

**What done is.** A reversed copy and a knot-inserted copy each read as
one run at both scalars. Reversal is the net read backwards; a common
refinement of the two knot vectors would answer the other.

## Closed

Two spans that keep step from one of their ends to another are brought to one
net (cut, raised, and given each other's knots) and read by their farthest pair
of control points, once (`curve_pair/walk.rs`, `in_step_run`): run back, with a
knot inserted, raised, a part of the other, and a line against a straight
spline. Whole copies are read at `Interval` too. What is not in step is
`work/nearcopy/two-edges-on-one-curve-whose-parameters-do-not-keep-step-refuse.md`.
