---
id: a-foots-overruled-gap-escalation-stays-on-the-log-where-its-clearance-reads-the-point-off
kind: issue
title: A foot's gap that ends undecided leaves its escalation on the log though the clearance read after it decides the point off the carrier: 450 calls in the suites at f64 and Interval, none inside a drive
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P2
cost: E
---


## Measured

By the gap-after-clear lane's census of `Foot::on_carrier` (2026-12-05,
tree `dc6e62d553`, the fast set of `geom`, `geom-brep`, `topo`, `sweep`
and `editor-core`, and `editor-core`'s whole suite): the combination
"gap undecided, clearance Positive, returns Off" occurs 450 times, 193
at `f64` (two `topo` unit rows that read the reader directly) and 257
at `Interval` (`sweep` rows and corpus documents evaluated at
`Interval`). In 57 of the `Interval` calls and all 193 `f64` ones the
gap's escalation is the first on the frames open on the thread. None
is inside a drive's leaf replay or a symbolic session, on the suites
run or on the tour's first drive.

## What is wrong

The call's answer (Off) is decided, by the clearance, and the reading
that did not decide still leaves its escalation behind. A reader that
takes a node's first escalation as its outcome (`classify_replay` in a
drive) would read such a node undecided on an ask the call itself
overruled. That is inferred from the rule; no drive reaches the
combination today, so nothing is known to be wrong in a verdict.

## The fix, as far as it is known

Where the clearance decides the point off, the gap's escalation is not
the call's and should not outlive it: read the clearance first, or take
the gap's reading in a scope whose escalation is dropped when the
answer is decided otherwise. Before building: check whether PR 7700's
ruling (a record holds a reader's answer, not its route) already makes
this the same thing, in which case this row closes into that unit.

Found while re-scoping
`the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off`
(closed 2026-12-05).

## 2026-12-06: inside a drive after all, and a foot that encloses a whole turn (M30)

M30 (`probe/briefs/M30-report.md` on `boxfinish/briefs`) meets this
case as `curve_carrier_gap`, the first escalated predicate in 20 builds
at the nominal that `f64` decides clean (the die's composed selection,
a slot across a sunk boss, a shell over a revolved ball), at
`Sym<Interval>` as at plain `Interval`.

- **"None inside a drive" holds for the CI sets only.** The tour's cut
  plate is driven by a nightly row
  (`tolerance::tests::the_cut_plate_evaluates_over_its_study_box…`),
  and its toleranced build holds this escalation at every one of the
  plate-verdict grid's 512 offsets, at both box scalars. What the
  escalation costs that drive is not measured. Re-banded P3 to P2 on
  it.
- **Why the gap is undecided, traced one step:** on the representative
  (`lib_g17_shell_node::a_sealed_shell_over_a_revolved_ball…`) the
  foot's parameter on a circle encloses one whole turn,
  `[-3π/2, π/2]`, at a box of no width, so the gap reads `[0, 0.114]`;
  the clearance then decides Positive (0.0806). Why a foot at a point
  encloses a turn is not traced, and is the first thing to find: it is
  a wide read with no box to blame.

(BOXFINISH orchestrator)

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).

## Closed (2026-12-24, tracker clean-up): fixed

`Foot::on_carrier` (`crates/geom/src/curves/on_carrier.rs`, `placed`) now asks one question of two readings through `read_in_turn_with`, inside the reader door. Where the bound answers Off, the record holds that answer and not the gap's escalation, which is the ruling this row asked to be checked.
