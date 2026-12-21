---
id: early-band-refusals-the-design-does-not-record
kind: issue
title: Early band refusals the walk takes in place of an unbuilt reading are a class DESIGN does not record (unled_at_collapse, OpensWithinBand, RulingsWithinBand)
status: open
opened: 2026-12-21
priority: P2
refs: [a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate, a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge]
---


## The question (to Ev by [ev] PR)

Does DESIGN record the class of early band refusals, and if so, how?

## Finding

The embedding question ends the walk early, typed, in at least three places where a cell pair can only be read by an order or a reading that is not built:
- `injective::unled_at_collapse` → `CollapsedChart`: the chart leaves a collapsed side at no first order at a cell's middle;
- `injective::opens_within_band` → `OpensWithinBand`: a corner whose opening every lever below the pair reads within the band;
- `injective::one_heading_at_collapse` and `unturned_at_collapse` → `RulingsWithinBand` (`embedgate/area-floor-bound`): rulings leaving a collapsed side within the band of one heading. **Removed on `embedgate/second-order-collapse`** (2026-12-21): the early-refusal fork converged, over two rounds and three designers, on "a refusal before the budget must lose no certificate a deeper walk would make" (`[ev]` PR 9735 carries the DESIGN sentence), and its band test does not meet that. Today's DESIGN text, "Where neither resolves, the walk's budgets refuse it", already allows the removal.

DESIGN `[topology.tiers]` says what the walk does with a pair it cannot read: "A pair neither certified nor shown to cross is split. Where neither resolves, the walk's budgets refuse it." Where a reading is not enough, it says "The next order is then read". It records no refusal the walk takes before its budgets, in place of the next order. Each of the three:
- refuses and never certifies;
- can lose a build a deeper walk or a higher order would make;
- ends the walk, so it can mask a crossing elsewhere (`work/embedcorner/a-depth-0-typed-refusal-ends-the-walk-before-a-crossing-elsewhere-is-reached.md`).

Each was added because the budget refusal it replaces costs minutes on a body the gate meets in its own tests: ten minutes on the pinned joint that found the third.

## What would settle it

A ruling from Ev on whether DESIGN states the class (a band refusal in place of an unbuilt order, typed, never a certificate, with its masking hazard), or whether each such refusal must instead wait for the order it stands in for. This row only asks the question; it decides nothing.
