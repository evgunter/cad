---
id: no-row-reads-the-reach-margins-tilt
kind: issue
title: The bracket that a spline crossing is charged on a ray can be zeroed with every row green
status: open
opened: 2026-12-11
priority: P3
cost: E
---


Two of the three terms this row was opened for are gone: the reach reads its
climb from the carrier's residual less its bend, with no tilt and no rounding
charge (PR 11880). What stands is the third.

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at review (R1's
mutant M10 survives). This predates the PR: the old arm charged the
bracket the same way.

`solid_contain::spline_crossings` (`crates/topo/src/solid_contain.rs`)
enters a spline face's crossing on the ray as its proposal's candidate.
Its charge is half its bracket, `(hi - lo) / 2`. The ray walk orders the
hits and decides each advance against the ray's start with that charge.

M10 sets the charge to zero, and every containment row still passes.
No row puts a spline face's crossing within its bracket of another hit
or of the ray's start, where the charge decides the order or the graze.

**What it needs:** a row where a spline face's crossing lies within its
bracket's half of another face's crossing, or of the ray's start. The
walk must then refuse or retry the ray, and not order the two by their
candidates.

## Banded (2026-12-24, tracker clean-up)

P3, cost E: a row for a term of the ray walk that a mutant can drop unseen. The
code is right today.
