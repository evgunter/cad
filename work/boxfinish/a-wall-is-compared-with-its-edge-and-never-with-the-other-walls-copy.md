---
id: a-wall-is-compared-with-its-edge-and-never-with-the-other-walls-copy
kind: unit
title: How two walls meet is read about the edge itself, and their two copies of it are never compared
status: closed
opened: 2026-12-23
priority: P1
cost: H
closed: 2026-12-24
pr: 10661
branch: boxfinish/the-edge-rule-on-main
---

A loft whose section moves with a parameter certifies over no box: its two walls' copies of the row between them are compared number for number, and no moving number is known equal to another. The rule that replaces the comparison is C7's and C2's text in this PR (`crates/geom-brep/README.md`).

Closes `main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary`, with PR 9843's cells for the finish.

## What to build

1. The contact reader (`net_cover`) takes the edge's carrier and the two *certified* images, and reads `det(C′, D₊, D₋)`: `C` the edge's curve, each `D` the direction in which that face leaves it, at its own image of the same parameter. `Posed::same_row` and `SpanLocate::same_structure` go.
2. It cuts at the union of the two charts' breakpoints. No knots are compared for equality, and no span inside the edge is skipped for being short.
3. The stations read the same angle (`sine_reading`, `row_transversality`, the station fold). For a row, `D` is the chart's own derivative across it; for an analytic face, `n × C′`.
4. A tie read at second order (`FaceJet::bend`, `chart_jet_arm`) has the same ripple in it: measure it, and cure it the same way or file it.
5. The loft drops its own comparison and always states the shared row where it is one by construction.

Rows: a pair whose copies differ in the last digit, in weights and in knots; a ripple within ε over a short span, a touch; a true lean past the band beside it, a crease; the loft over a box, build and finish, alike with `f64`. Before it freezes, the station trace that found no class changed in `sweep`, on `topo`, the importer and the demos.

Review: dual, H. It decides the class of every spline edge.

Prototype, never to merge: `boxfinish/probe-turn-about-the-edge` @ `20b451f1fc`. The designers' reports: `boxfinish/briefs`, `probe/briefs/c7-touch/`.

## Built (PR 10661)

As above, on main without PR 10099's meter, with C7's words in `crates/geom-brep/README.md`. An arc rim is not built this way: it keeps the comparison of the walls' copies (`work/embedsmooth/an-arc-rim-of-two-walls-is-read-off-their-copies-and-not-the-edge.md`), and `SpanLocate::same_structure` stays for it. What else is left has its rows on EMBEDSMOOTH's and RESTFRONT's slates, named in the PR.
