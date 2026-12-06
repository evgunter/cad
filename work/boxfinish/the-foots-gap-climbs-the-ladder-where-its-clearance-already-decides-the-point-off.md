---
id: the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off
kind: unit
title: A foot's gap climbs the symbolic ladder to no answer where the clearance read after it decides the point off the carrier: a third of the tour's leaf time with the box arm off, once the wall's roots are bounded
status: closed
opened: 2026-11-29
priority: P1
cost: M
branch: boxfinish/gap-after-clear
closed: 2026-12-05
---



Found by the probe lane's split of the tour's leaf time (M16) and traced
by the wall-roots lane (PR 7724), 2026-11-29. Filed on this slate
because the cost is the box scalars' tier-3 cost (this program's
charter); the code is `geom::curves::on_carrier`, which CONIC and
ONECOPY own, and both logs carry a note.

## What is wrong

`Foot::on_carrier` (`crates/geom/src/curves/on_carrier.rs`) decides the
foot's gap first (`curve_carrier_gap`, through `decide_reported`, so an
undecided numeric reading climbs the symbolic ladder), and only then
reads the lower bound on the point's distance from the whole carrier
(`curve_carrier_clear`). Where the gap is undecided and the clearance
decides positive, the answer is `Off` and the gap's outcome is thrown
away: the climb bought nothing.

At a box scalar these climbs cannot answer. The foot's parameter is
minted by `polish` through `T::from_computed`, which at `Sym` is an
opaque atom, so the gap is no structural zero and the point reading
(PR 7712) declines on the opaque value: every rung is climbed to
nothing.

## Measured (the tour's first drive, the switch's box arm off, three alternating runs a tree)

| tree | leaf time | of which `curve_carrier_gap`'s ladder | slow climbs |
|---|---|---|---|
| main (with PR 7712) | 420 / 446 / 452 s | 54 to 58 s | 366 |
| PR 7724, held spelling first | 545 / 561 / 592 s | 165 to 176 s | 1,175 |
| PR 7724, main's spellings as the nodes | 549 / 580 / 586 s | 164 to 180 s | 1,170 |

Verdicts 211 / 301 / 511 on all three. Every other predicate's ladder
is 7 s or less on all three (the point reading refutes them).

PR 7724 does not cause the climbs; it uncovers them. On main 4,464 of
these asks carry an invalid margin (the seed `q + d·t` was unbounded
through an unbounded root), and the tier asks nothing of an invalid
margin. With the wall's roots bounded those seeds are bounded, the gap
reads `[0, ~1e-2]`, undecided, and they climb. The same climbs are on
main today wherever the seed is bounded: 3,208 at 14.8 ms each before
PR 7724, none answered.

## The final state

The gap's ladder is climbed only where its answer can be used. A gap
that reads zero numerically is `On` as today; a gap undecided at the
numeric reading does not reach the tier before the clearance has been
read, and where the clearance decides the point clear the answer is
`Off` and the tier is never asked about the gap. Where neither decides,
the refusal names what it names today.

What is on a node's record changes with it (a gap escalation that is no
longer raised), so decision logs and pins move: each is re-cut with
what moved, and no verdict may turn.

## Done when

- The tour's first drive with the box arm off, on PR 7724's tree with
  this change: leaf time no higher than main's (420 to 452 s above),
  verdicts 211 / 301 / 511, the invalid asks PR 7724 removed still
  gone, and `curve_carrier_gap`'s ladder at or under main's 54 to 58 s.
- A row that is red without the change: a foot whose gap is undecided
  over a box and whose clearance decides positive asks the tier nothing
  about the gap (counted), and answers `Off`.
- A two-tree differential over `geom`, `geom-brep`, `topo`, `sweep`,
  `editor-core` and the tour: no verdict turns; every record that moves
  is listed with why.
- The same shape swept for: a reading decided through the tier whose
  outcome a reading taken after it makes unused (`Foot::restart`'s
  detached gap, the piece walk's readings, the other `decide_reported`
  pairs in `geom` and `geom-brep`). The hit list with each disposition
  is in the PR body.

## Not this unit, noted for their owners

- A foot's parameter is opaque at `Sym` (polish's `from_computed`), so
  no reading of a foot's gap can be refuted at a point or proved by
  form. Whether a foot should carry an expression, or its bracket for
  the point reading, is a question for SYM and the foot's owners; the
  implementer files it there if the measurement after this unit still
  shows gap climbs that cannot answer.

**Letter and tier:** M; a single FULL review (a core reader every
on-carrier decision goes through; the change is small and its claim,
"no verdict turns", takes a differential to believe).

## Closed (2026-12-05): not built; the premise does not occur on a drive

The unit was re-scoped to three measurements when its lane found that
its "Done when" could not be met as written, and the measurements
close it (lane report, branch `boxfinish/gap-after-clear` at
`037706c14c`; `work/boxfinish/log.md`, 2026-12-05).

- **The combination the title names has no instance on a drive.** A
  census of every `Foot::on_carrier` call over the fast set of five
  crates (1.85 M calls) and `editor-core`'s whole suite (26 M): "gap
  undecided, clearance Positive, Off" occurs 450 times, at `f64` and
  `Interval` only, never under a symbolic session and never in a leaf
  replay; on the tour's first drive, 0 of 312 calls. A gap the tier
  proves zero from an undecided value occurs nowhere measured.
- **The climbs that answer nothing are real and are the tier's.** On
  the drive, 192 gap climbs end undecided with the clearance undecided
  too. Four traced: the margin's graph holds `Hull` nodes (the foot's
  angle window and the period's tie), the point reading declines a
  whole reading on a hull, so nothing is refuted and the ladder climbs
  a form (`sqrt(a + b + c)`) no rung can answer. At every sampled
  member the value is definite, 1.7e-4 clear of zero; over the box it
  is `[0, 9.8e-3]`.
- **The cost this row was filed for is gone from main for another
  reason.** On the tour's first drive, quiet, box arm off: main
  `ffb39e17b4` spends 0.85 to 0.98 s on the gap's ladder (208 climbs of
  1,548 asks) of 274 to 285 s of leaf time; the wall-roots base spent
  7.1 to 7.2 s (192 climbs of 312). The row's own figure (3,208 climbs,
  a third of leaf time) was main at `4b57f4dc01`; which of the 246
  commits since moved it was not found.

Where the residue is held:
- the hull that declines the point reading:
  `work/sym/a-margin-over-a-hull-declines-the-point-reading-and-climbs-to-nothing-where-every-member-reads-it-definite.md`;
- the ray's foot reading millimetres wide over a box of hundredths:
  `work/inside/a-rays-foot-on-a-curved-edge-reads-millimetres-wide-over-a-box-of-hundredths.md`;
- the overruled escalation left on the log at `f64` and `Interval`:
  `work/boxfinish/a-foots-overruled-gap-escalation-stays-on-the-log-where-its-clearance-reads-the-point-off.md`.

No source changed and no review ran; no experiment row (dispatched
under the concluded model comparison).
