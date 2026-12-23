---
id: an-interval-with-double-double-ends
kind: issue
title: An outward-rounded Interval with double-double ends, for the sign reads an f64 Interval cannot place (ONEROUND's 17 grazing-circle carriers)
status: open
opened: 2026-12-17
priority: P2
cost: H
design: true
---


## What

`geom_core::exact::Dd` (PR 9494) is a double-double whose operations
round to nearest within a cited relative bound. Nothing in the tree
encloses a real value at double-double width. `Interval` has `f64`
ends, and `Dd` gives a point value with a bound but no directed
rounding. A sign that an `f64` `Interval` straddles therefore has no
next rung short of the exact expansions.

## The use case

The case is ONEROUND's, recorded under "A use case beyond the oracles"
in `double-double-arithmetic-is-spelled-in-five-places` (PR 9494; `docs/doc-ledger/spare-leaves-the-tracker.md`).
PR 9001's walk along a conic against a torus could have answered 17 more
carriers if a sign read in double-double, past a floor of its own, had
placed a root on its undecided arm. Each carrier is a circle 0.1 to
10 µm from grazing a torus. Today those carriers refuse as a tangency.
Ev deferred the sentence on PR 9001 on 2026-12-16 and marked the case as
one where "having a double-double type would be useful". That item's
text notes that an outward-rounded type, an `Interval` with double-double
ends, would answer the case with no new sentence about rounding.

## Fix

Open before a lane builds it (hence `design`): whether this is a new
`Real` scalar, with every generic body monomorphised at it, or a
standalone enclosure that only the sign read calls.

An enclosure with `Dd` ends, rounded outward. Each end is either
widened by its operation's cited bound or computed with directed
rounding. It should implement only the operations that sign read needs.
Re-open PR 9001's 17 carriers against it.

The priority is P2, because no natural geometry is blocked: the
carriers are refused, not mis-answered.

Moved from SPARE to SCALAR on 2026-12-19 by `git mv`: filed on SPARE by PR 9494's fix pass, whose program holds no charter of its own. Id and body unchanged.
