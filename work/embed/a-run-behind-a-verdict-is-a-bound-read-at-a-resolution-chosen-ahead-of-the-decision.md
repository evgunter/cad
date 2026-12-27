---
id: a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision
kind: issue
title: a run behind a verdict is a bound read at a resolution chosen ahead of the decision it serves
status: closed
opened: 2026-12-05
closed: 2026-12-24
pr: 8634
priority: P1
cost: H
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

## Ruling

Ev on PR 8367 (2026-12-05), to both decisions as the two designers
recommended them: "1. sounds great! 2. sure, sounds good".

1. **The embedding question measures the run itself**, on its
   interval lane, as an enclosure: a low end (the least piece-pair
   distance from below) and a high end (the least distance between
   points on the two curves), refined by cutting the pieces that hold
   the low end until each margin the run enters resolves (the levered
   product, and at a tangent contact the sagitta). Tier 3 keeps no
   run. Every piece count goes, and so do the kept-run slots on tier
   3's facts and `keep_fan_runs`' guess. The set-aside answer was a
   keeper in tier 3 refined to a stated fraction of the run.
2. **`[tolerance.measure]` binds any bound a kernel decision stands
   on**: "it is refined against that decision, never to a resolution
   chosen ahead of it."

## What the build owes

From both designers' closing statements (the rounds are in `log.md`,
2026-12-05):

- The margins are handed to the reader as closed data, one per margin
  the run enters; done means all pass at the low end. The high end
  alone within the band is the same decision's in-band arm, read
  early: refused at once with the two parts and the length, justified
  geometrically (a part within the band of a cell of the other face).
- Refinement is deterministic and best-first from one initial state
  per pair and shared cell, its cuts counted against the gate's fixed
  constant per pair; a pass is monotone under refinement.
- A face with no nearer part has only a low end; no high end is
  invented for it.
- Pins: a strip swept toward the band on a spline edge and on a conic
  edge, passing wherever the true run times the sine exceeds the band
  by a stated margin and refused at once inside it; one row at 1.5
  bands on a curved edge; the rounded cylinder's 1.08e-4 edge.
- Kernel cost, measured on the seam band, the tour's spring and the
  thread-invariance walk.

- From the review of `embed/conic-run` (PR 8394, 2026-12-06), for the
  unit that rebuilds the far side: `Locus::Pieces(Pieced,
  Option<Gauge>)` holds "a gauge exactly when the carrier is an
  ellipse" by `Locus::of` alone, and is to be a type that says so;
  and that unit owes the body
  `no-negative-body-row-reaches-a-run-read-twice-too-long` asks for,
  which neither the author nor the reviewer could build against the
  far run on main.

## How it is cut

The near side lands first, in the unit on `embed/near-run`, which
cannot land on fixed counts (`log.md`, 2026-12-05 22:35Z). This row is
what remains behind it: tier 3's kept runs removed, the far side read
by the same reader in the same place, and the far run's fixed covers
gone. Its spec is cut when the near-run lane's kernel measurement of
the search is in.

## Parked on the unit that removes the lever (2026-12-06)

Ev's ruling on PR 8452 takes the lever out of the certificate path:
no length gates a cell's certificate, and tier 3 keeps no run for the
question. This row is re-read at the measure-first of
`no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`,
which says what of it survives.

## Closed (2026-12-24)

The question reads no run, near or far, so none is read ahead of a
decision. `[tolerance.measure]` binds the part, rest and head asks, whose
brackets are refined against the band. Tier 3's kept runs, which nothing
reads, are deleted by `tier-3-keeps-no-run-for-the-embedding-question`.
