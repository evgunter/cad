---
id: the-hull-bound-stops-on-its-own-stall-and-its-story-names-the-stop
kind: unit
title: the edge certificate's hull bound stops on its own stall and its story names the stop
status: closed
opened: 2026-12-12
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/hull-stop
refs: [9022, 9029]
closed: 2026-12-15
pr: 9029
---


The census's U14 (Q8), on the state three designers agreed in ten rounds (`[ev]` PR 9022; the fork's rounds are in `work/oneround/log.md`, 2026-12-11 and 2026-12-12). Built on that recommendation; it merges after Ev answers PR 9022.

## The state

The edge certificate's hull bound ("limb 2": a hull halved until its bound clears the band) stops on the stall and work stops it already has, and its refusal says which one fired. It holds no number standing for rounding.

- Deleted: `round_floored` and `ROUND_FLOOR_FACTOR` (`crates/geom-brep/src/pcurve_cache/projected.rs`), `CarrierNet::rounding` and `NetSize.rounding` (`crates/geom-brep/src/carrier_net.rs`), `KERNEL_LIMIT_ROUNDING_FACTOR` and `KERNEL_LIMIT_EXTENT_FACTOR` and the three-way story they pick (`kernel_limit_end`, `crates/geom-brep/src/recourse.rs`).
- The story "split the edge into shorter edges" goes: a designer measured that the far half of an edge keeps the whole edge's bound, and DESIGN `[tolerance.recourse]` says no refusal names a lever the decision does not. The 12 km fixture that pins it lies outside admission.
- No `Interval` reading is added to the loop, and no per-span floor.

## Done when

The lane counts what moves, base against head, at ε 2e-13, 1e-12, 1e-9 and 1e-6: every row of the suites that reach limb 2, by outcome (certified, refused on which stop). A designer's run found no outcome moved in the suite with the floor removed; the unit re-takes that. A class of valid bodies that newly refuses is reported to the orchestrator before the push (it goes to Ev before it lands).

## Tier

M, a single FULL review on Fable 5.2: a stop rule changes, so "nothing newly refuses" is a claim to falsify by execution.

## Closed

Merged as PR 9029 on 2026-12-15. The row was left open on the tracker by an oversight and closed on 2026-12-18 (found by the definite-sign re-scoping).
