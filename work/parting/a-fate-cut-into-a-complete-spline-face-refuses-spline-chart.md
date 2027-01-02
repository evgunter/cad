---
id: a-fate-cut-into-a-complete-spline-face-refuses-spline-chart
kind: issue
title: A fate cut's mef or mekr into a complete spline face refuses PcurveMint SplineChart: the cut is a real edge on the chart, whose row only the fitted lane derives
status: open
opened: 2026-10-31
priority: P2
cost: M
---


Filed by SPLICE's `a-pierce-of-a-spline-face-cannot-mint-its-ring-vertex`
lane, as a hit of its sweep. It has not been witnessed on a run.

## What

`boolean::fate::chord` (`crates/topo/src/boolean/fate.rs`) writes a
kept edge's curve into a piece of the dropped face with `Body::mef`
(the `MefSite::Lone` and `MefSite::Chords` arms) or `Body::mekr`. On a
face whose rows are complete on a spline chart, with no null edge
holding a loop open, the site mint refuses before mutating:
`pcurves::site_walks` returns `SiteRowRefusal::SplineChart`, because the
new edge's row derives only through the fitted lane, which the
`Decide`-generic operators do not carry.

Unlike the pierce ring's chord strut, which `Body::ring_vertex` now
replaces with a door that owes no row, a fate cut is a real edge that
lies on the chart and stays. So no strut-free answer applies here. Its
row has to be derived on the spline chart, or the face's rows have to
be dropped until the producer's closing mint (C4: "A topology door may
drop rows mid-surgery").

## What it needs

A witness first: a boolean whose fate pass cuts a kept edge into a
minted NURBS face of the dropped operand while no null edge holds that
face open. If the pipeline cannot reach that state, close this with the
argument.

## Slate triage

2026-11-01: moved from `work/cleave/` by CLEAVE's split on its semantic seams (Ev, in chat: CLEAVE measured 114 budget points against 30). PARTING holds the parting's reading of edges lying in faces and the cuts on spline faces; id and body unchanged. (CLEAVE orchestrator)

## A witness, once a spline edge in a face has a normal (SECTARMS, 2026-12-24)

A square loft of half-widths 1.4, 1, 1.4 at z = 0, 1, 2 (v-degree 1), whose
ring edges at z = 1 are splines, cut by a box whose face `x = 1` holds one
of them. On main it refuses earlier, at the reading of that edge's normal.
On a prototype that reads the normal it refuses here, `PcurveMint` with
`SplineChart`. The prototype was on main at 1a12c31d22d and is not a branch.

## The witness builds; the fate cut's own is still owed (SECTARMS, 2026-12-26)

P1 while SECTARMS holds it. The witness above does not refuse at a fate cut:
it refuses at the *parting* (`slit::part`), whose `mef` draws the edge's
second copy into the wall beside it. That copy runs along an edge that the
wall already stores an image of, so it now takes that image
(`Body::rows_along`), and the pose builds. Its rows are in
`crates/sweep/tests/a_spline_edge_lying_in_a_face.rs`.

A cut that runs along no edge of the wall (`fate::chord`) still refuses as
filed, and still has no witness.

## Back to P2 (PARTING, 2027-01-02)

It was P1 while SECTARMS held it. Its own witness builds since then, and what is left,
a `fate::chord` that runs along no edge of the wall, has never been witnessed.
