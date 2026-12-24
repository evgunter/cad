---
id: the-ray-walks-spline-charge-is-pinned-by-no-row
kind: issue
title: The ray walk's charge on a spline face's crossing (half its bracket) is pinned by no row: a zero charge passes every containment row
status: closed
opened: 2026-12-02
closed: 2026-12-24
---


## Finding

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at review (R1's
mutant M10 survives). This predates the PR: the old arm charged the
bracket the same way.

`solid_contain::spline_crossings` (`crates/topo/src/solid_contain.rs:3866`)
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

## Closed (2026-12-24, tracker clean-up): merged into `no-row-reads-the-reach-margins-tilt`

`no-row-reads-the-reach-margins-tilt` carries this row's sites and its fix.
