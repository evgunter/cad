---
id: the-folds-march-at-1e-6-gives-two-samples-since-pr-10853
kind: issue
title: At ε 1e-6 the fold's march gives two samples where its row expects two arcs, since PR 10853
status: open
opened: 2026-12-29
priority: P2
cost: M
---


## What

`geom-brep::all`
`ssi_limb3_one_arc::the_fold_answers_its_two_arcs_paired_as_the_locus_pairs_them`
(`crates/geom-brep/tests/ssi_limb3_one_arc.rs`) fails at ε 1e-6. At `L = 1.2w` it
expects the fold's two arcs, and the plane × spline door refuses:

> the march gave the branch 2 samples, short of the fit's four, and no gap between
> them halves (0 in the band, 0 not settling where the surfaces cross clearly, 1
> settling outside the wall)

It passes at the default ε. It is a refusal, not a wrong pairing.

**Turned by SECTARMS's PR 10853** (`9c4e2be5cbd`, "A march's exit is the first
crossing its locus meets, on any side"). Bisected locally by GREEN lane A over
main's first-parent merges from the 12-26 nightly `8ac85a28f17`, at ε 1e-6: green
at `c7b82f58de3` just before it, red at it in these words (the fit then said "the
cubic fit's four"). Still red so on main `7b1271a29d6`. Filed from
`work/green/main-red-the-fold-at-1e-6-gives-its-march-two-samples-where-the-row-expects-two-arcs.md`.

The row is pinned at ε 1e-6, at main's reading.

## What would close it

The march's new exit leaves the gap between the two samples settling outside the
wall. Either the exit should not stop the branch there, so the fold answers its two
arcs at 1e-6 as at the default, or the refusal is right at that band and the row
states it, with the reason. A fix takes the pin out.
