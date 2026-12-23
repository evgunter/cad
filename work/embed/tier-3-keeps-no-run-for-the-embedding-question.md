---
id: tier-3-keeps-no-run-for-the-embedding-question
kind: unit
title: tier 3 keeps no run for the embedding question: the kept runs and their doors are deleted
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
parent: no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question
branch: embed/tier3-keeps-no-run
---


## What

Part two (B) of `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`,
cut out as its own unit (log, 2026-12-06 19:00Z). Ev's ruling on PR 8452
(`docs/DESIGN.md` `[topology.tiers]`): no length gates a certified
pair's proof. Parts one (`embed/no-run-gate`) and (A)'s first step
(`embed/contact-depth` @ `ca3125e738`) take the last production reads
of a kept run out of the certificate: `extent_of` is `#[cfg(test)]`
there, and `Facts.edge_runs` / `vertex_runs` are marked dead outside
tests. This unit deletes what tier 3 kept for the question and what
serves only that.

## Scope

- The kept runs and their readers: `extent_of`, `Facts.edge_runs` /
  `vertex_runs`, the `spanned` raise (`Facts::raised`) in
  `crates/topo/src/injective.rs`; in `crates/geom-brep/src/extent.rs`
  `Locus`, `EdgeLocus`, `BoundaryStations::run_from*` and what only
  they call; the far run's public doors that take a span nothing reads
  (`EdgeLocus::of`, `BoundaryStations::run_from_edge`,
  `run_from_edge_by_covers`, `WedgeReach::run_from_edge` /
  `runs_from_edge`), each of which goes with its last caller or, if a
  caller outside the question keeps it, loses the unread argument.
- What stays is named with its reader: `wedge_reach.rs` is tier 3's
  own reading; `Gauge` and the covers' near reading are read by
  `embed/near-run` and `embed/cover-gauge`.
- No verdict moves. The measure is the proof: every population reads
  the same before and after, receipts included.

## Rows it settles or re-reads

`a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`,
`one-run-per-pair-is-levered-at-the-least-sine-in-a-cell`,
`a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3`,
`no-negative-body-row-reaches-a-run-read-twice-too-long`,
`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run`,
`a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs`,
`a-spline-shared-edge-is-read-from-its-own-arc-so-a-run-along-it-counts`,
`the-near-run-reads-from-the-shared-edges-own-span-where-the-far-run-reads-its-whole-carrier`:
for each, whether it closes with the deletion, is moot, or survives as
a property of something that stays (and of what).

**Review tier: single, FULL, on Fable 5.2.** A large deletion the
compiler mostly proves; the risk is a reader outside the question
losing something it read (tier 3's own wedge reading, the covers), a
door left with an argument nothing reads, and rows deleted that
pinned something still true. Not dual: no verdict path changes if the
measure holds, and a verdict that moves stops the unit.

Stacked on `embed/contact-depth`, which is stacked on
`embed/no-run-gate` and `embed/near-run`; it lands after them.

## The scope changes: check 4 keeps a reader (2026-12-22)

RESTFRONT's PR 9727 (Ev, yes) has tier 3's check 4 hold a crease over the narrower face's run, and `restfront/check4-meter` builds it. So part of the run machinery this unit lists for deletion (`BoundaryStations::run_from*`, the kept runs) gets a reader outside the embedding question. Before anything is deleted, read the scope above again against that unit's branch and `work/restfront/log.md`: what check 4 reads stays, named with its reader, and what only the question read goes. (EMBED orchestrator)
