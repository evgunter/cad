---
id: a-run-on-a-thin-torus-past-a-shallow-crossing-outruns-the-run-budget
kind: issue
title: a run on a thin torus from a shallow crossing to an arc's start outruns the run certificate's budget
status: open
opened: 2026-12-17
priority: P2
cost: E
---


Filed by SPLICE lane I, 2026-12-17, from the 864-arc battery of `a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting` (the battery is `analysis/oneround/conic-distance-walk/cdw_edge_pos.rs` on `oneround/conic-distance-walk-wip-alt-probe`).

## The finding

After that row's fix (`curve_face::cross`, `Walked::past_ends`), 13 of its 98 rows still answer "no meeting":
- each arc starts within ε of the torus, 1e-5 m (1e7 ε) past a shallow crossing;
- all are at ε = 1e-12;
- all are on R 100 / r 0.01 (`thin`) or R 300 / r 299.99 (`closed300`).

The walk locates the crossing and refuses its place by its slack meter, and the end rule is read at the slack window's edges (`Span::place_root`). In each of the 13, that reading answers `Past`, because `carrier_distance::run_within` does not certify the run from the window to the start.

Sampled in `f64` (2000 points), the run stays within ε of the torus throughout. The certificate gives up because it runs out of `RUN_BUDGET` (64 pieces). The torus's reach is about 0.01 m on both tori, so the curl term is about 100 m⁻¹. Holding `curl·ℓ²/2` under 1e-12 then needs pieces about 1.4e-7 m long: roughly 70 leaves, or about 140 pieces in the bisection, over a 1e-5 m run.

With `RUN_BUDGET = 1024` (an experiment, not landed), 12 of the 13 answer the start's meeting, and so does one of the 17 gap-band rows. `run_within` answers `false` both for a run definitely off and for one it could not certify (its own doc says so), so these rows read as "no meeting" rather than as a refusal.

## What would close it

Either:
- a budget, or a piece bound, that certifies such runs: a perf question, since every end reading pays for it on runs that are not on the surface;
- or a three-way reading (on / off / not certified) that refuses typed where it is not certified. That also bears on the 17 gap-band rows, which the parent row leaves open.
