---
id: a-foots-overruled-gap-escalation-stays-on-the-log-where-its-clearance-reads-the-point-off
kind: issue
title: A foot's gap that ends undecided leaves its escalation on the log though the clearance read after it decides the point off the carrier: 450 calls in the suites at f64 and Interval, none inside a drive
status: open
opened: 2026-12-05
priority: P3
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
