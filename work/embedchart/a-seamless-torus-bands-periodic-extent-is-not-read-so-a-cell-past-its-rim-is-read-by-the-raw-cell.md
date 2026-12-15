---
id: a-seamless-torus-bands-periodic-extent-is-not-read-so-a-cell-past-its-rim-is-read-by-the-raw-cell
kind: issue
title: A seamless torus band's v extent is not read, as its loop winds u, so a cell a rounding past its rim is read by the raw cell, not by the band
status: open
opened: 2026-12-15
priority: P3
cost: M
---


## Finding (2026-12-15, lane `embedchart/band-extent`)

`face_extent` (`crates/topo/src/injective.rs`) bounds a torus face on a
periodic axis only where its outer loop closes in the chart
(`Boundary::closes`) and the hull spans less than a turn of that axis.
A **seamless** torus band, its two rims each winding `u`, does not
close, so its `v` stays free (`Extent::Known`'s `None`): every cell is
read as the raw cell on `v`, and a cell a rounding past a rim, holding
none of the band, can be read by nothing (the shape the bar's seamed
band had before this lane:
`a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator`,
closed). The
rims' hulls do not decide the side alone: the band and its complement
band share them.

No witness needs it: the bar's bands are seamed. Filed as the general
form both designers of `embedchart/design-band-extent-*` named.

**The rule (designer 2, `notes/design-band-extent-2.md` on
`origin/embedchart/design-band-extent-2`):** on a chart with no singular
set, for a face whose boundary winds `u` once and `v` never, lift to the
cylinder. Each rim that winds `u` cuts it in two; its side is the sign of
its `u`-winding (`Winding.deck.u`, an exact integer) times the face's
sense (`Boundary::orientation`). With hulls `I_L = [a, b]` (face above)
and `I_U` (face below), take the copy of `I_U` in the gap `(b, a + τ)` by
more than `chart_slack`; it exists and is unique exactly when the hulls
are disjoint modulo a turn. The bound is `[a, hi(I_U copy)]`, read by
`sheets` as a periodic bound (a `Some` on that axis of `Extent::Known`,
no reshape). Left free: hulls overlapping modulo a turn, an extent
within a turn's rounding, a count of winding loops other than two,
anything on a chart with a singular set. `lines_within` checks the
result; both rims claiming one side refuses `Structural`.

**What it needs:** each rim's own lift hull and winding sign on
`Boundary`, built in the boundary lift in `crates/topo/src/clearance.rs`
(EMBEDWALK's file) beside `loops`. Designer 2's rows: a cell in the
complement's hull gap that holds face presents (red if the side is
taken from the hull); a lobe crossing the rim is not `Vacuous`; wavy
rims leave `v` free; mutants flipping the winding sign, taking the copy
a turn low, and dropping the gap's slack test.
