---
id: a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision
kind: issue
title: a run behind a verdict is a bound read at a resolution chosen ahead of the decision it serves
status: open
opened: 2026-12-05
priority: P1
cost: H
design: true
---


The embedding question levers its reading beside a shared cell at the
**run**: how far the narrower face runs out from what two faces share
to where it first ends (`[topology.tiers]`). The run is a bound from
below, and it is read once, ahead of the question, at a fixed number
of pieces per curve, by a reader that does not know the decision the
run enters. Where a part of the face's boundary lies nearer the shared
cell than a piece's bulge, the run reads zero, the levered margin is
zero, no cell can pass, and a valid body is refused. Which bodies pass
then rests on piece counts chosen against the bodies in the suite.

## Where it is

- **The near run, on `embed/near-run`** (`geom_brep::Strangers::near_from_edge`,
  `Chord::below_circle`, `Chord::curved`): 64 pieces to a spline, 32 to
  an ellipse, 8 and 16 to a circle. Measured on the unit's merged head
  (gate profile, ε 1e-9): a band across a rod's seam (a strip about
  1e-3 wide between two ellipse arcs whose pieces bulge 7e-4 and
  5.7e-4) passes on main in 50 s and had not finished after 22 minutes;
  the tour's spring refuses at 32 pieces to a spline and passes at 64.
  The unit's own row is
  `a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run`,
  on its branch.
- **The far run, on main** (`Locus::distance_below`'s `Pieces` arm,
  `BoundaryStations::run_from_edge_by_covers`): stations against 64
  covers, the same class. Found by a designer reading main; no body is
  known that refuses on it.
- **Tier 3's kept runs** (`Tier3Facts`, `validate::keep_edge_run`,
  `keep_fan_runs`): tier 3 keeps the run and never reads it; the
  question is its only reader, and already raises the far side itself
  for a face with no such part
  (`a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3`).
  `keep_fan_runs` guesses which vertices will need a run.

## The design question

Put to the designers on 2026-12-05 (`log.md`, 21:22Z and after) and to
Ev as an `[ev]` PR on `embed/ev-near-run`. Both designers recommend
one final state: the question measures the run itself, on its interval
lane, as a bracket (a low end from piece pairs, a high end from points
on the two curves) that it refines until each margin the run enters
resolves; tier 3 keeps no run; every piece count and the kept-run
slots go. The answer turns this row into the unit that builds it.

The near-run unit does not wait on the answer: it lands on its counts
with the suite's bodies holding, and its tour guard goes when this
row's unit lands.
