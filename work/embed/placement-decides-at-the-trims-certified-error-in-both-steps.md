---
id: placement-decides-at-the-trims-certified-error-in-both-steps
kind: unit
title: Placement decides a chart cell against a face's trim at the trim's certified error, not the band, in both of cell_region's steps (the ball's clearance and the centre's placement), as PR 8521 approved
status: closed
opened: 2026-12-20
priority: P1
cost: H
branch: embed/placement-at-certified-error
closed: 2026-12-22
---


**Ratified and unbuilt.** PR 8521 (Ev, 2026-12-06: "this is probably
good") agreed that the fringe window is a defect mended in code:
"placement decides at the trim's certified error in both of its steps;
near a trim a part is read against the other face's boundary edge
against edge … described on the crate page". `[tolerance.measure]`
gained the sentence that binds it: "A reading that only builds such a
bound keeps or drops what it reads on certified error, and asks no band
of its own." The near-run unit (PR 8408) built the edge-against-edge
half and left placement's margin as it was (`work/embed/log.md`,
2026-12-06, "a band across a rod's seam"). No row carried the placement
half until this one, and `crates/topo/README.md` does not describe it.

**What it is.** `cell_region_lifted` (`crates/topo/src/cell_region.rs`)
uses the verdict's band as placement's own margin in both of its steps:
- `Ball::clear_as` clears a cell's ball of the trim only past one band;
- `place` → `contfp(…, band)` turns an in-band margin into `Undecided`.

So no cell within about a band of a trim is decided, inside or out, and
every reading that builds a bound from what placement keeps or drops
spends the band twice. Mended, both steps decide at the trim's certified
error (at most ε on a valid body).

**Who waits on it.**
- The rest-of-an-edge unit (P1). With today's margin, the head's bound
  from above rests on boundary points a band from the foot, overshoots
  the true distance, and refuses valid bodies: the neck at 100 bands
  4/48, the slotted pyramid 8 (lane measurement 2026-12-20,
  `embed/rest-of-an-edge` @`e91c693c62`). The fork's designers agreed
  in round 4 that the mend comes first under either answer
  (`analysis/design-fork/where-an-edge-first-leaves-the-band`, round 4).
- `two-faces-that-do-not-meet-a-slot-of-one-to-two-bands-apart-are-refused-by-budget`
  (P2): the walk's distance arm, the same window.
- The part reading's fringe window beside a trim (`clearance/part_distance.rs`).

**Measure first.** The rest-of-an-edge lane is measuring it now behind
a scratch switch (the feasibility table, and where a rest's time goes).
Its numbers are this unit's first evidence.

**Soundness is the risk.** A cell decided Outside at a margin finer
than the band must be outside by the trim's certified error. That error
has to be the edge's own (a fitted intersection edge carries one near
ε), never assumed. Pin that a crossing within a band of a trim still
refuses. The poles' and apexes' singular-set test has its own margin;
read it.
(EMBED orchestrator)

## Closed

Built by PR 9642, merged 2026-12-20: both of `cell_region`'s steps decide at the
trim's certified error. The row was left open by mistake. (EMBED orchestrator)
