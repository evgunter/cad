---
id: a-shared-chart-areas-sign-is-undecided-at-a-sixteenth-of-the-tolerance-where-main-certifies
kind: issue
title: kitchen_sink's union asks a face pair's shared chart area and leaves it undecided over a sixteenth of ε on two of its variables, once the gate runs at the node
status: closed
opened: 2026-12-23
priority: P1
cost: M
pr: 10004
branch: boxfinish/a-shared-chart-areas-sign-over-a-box
refs: [delete-the-box-scalar-sweep-leaf-switch]
closed: 2026-12-23
---


**It takes a certificate main gives.** Corpus document `kitchen_sink`,
the box one variable at half-width ε/16, on the deletion at `700b45667e`
(`boxfinish/probe-corner-gap`, `GAP_MODE=1`), with the closed foot's gap
fixed: the variables of mint ordinals 1 and 161 still leave the product
union (node 245) undecided, on `chart_region_shared` alone, twice each:
`[5.6e-17, 1.19e-9]` and `[5.6e-17, 1.48e-9]`. The corner-gap lane
measured that main certifies both in one leaf, and that they clear at
ε/64.

It is not the closed foot's cause. Both readings are the same to the last
bit under either of that unit's two fixes, so no bound carried on a
margin is in them.

Not traced: which face pair, its true shared area, and which of
`shared_area`'s readings (`crates/topo/src/chart_region.rs`: the matched
cycles, the walk, the witness) reports the margin.

## Traced (2026-12-23)

**The margin is not an area.** It is `bool_contact_edge`, the distance
from one interior-witness candidate to an edge
(`chart_region::interior_witness` through `contain::contfp`), caught in
the witness's frame and reported under `chart_region_shared`
(`k_stats::read_in_turn_after`: an attempt that ends unread but caught an
escalation ends undecided on it).

- **The pair** (measured): two coplanar walls of different solids, faces
  16 and 21 of the union, `1.5 x 0.625`, side by side on their common edge
  `y = 0` of the chart. They share an edge and no area, at every member.
- **What each reading says** (measured): the four matches are decided
  apart; the walk refuses `TouchingBoundary`, as at `f64`; the witness
  certifies nothing, as at `f64`, but one candidate reads undecided.
- **The candidate** (inferred from the printed corners): one corner's
  abscissa has the enclosure's middle a rounding off `0.5`, so
  `decomposition_witness` takes a slab one rounding wide. Its cell's
  centre stands `5.55e-17` from the wall's edge, which is the reading's
  lower end. The upper end is the box's width along the edge, not
  cancelled in `|p - foot(p)|`.

**At a real width** (measured, main's reader, `glued_pair_overlap` on two
prism ends side by side, the parameter moving the shared edge): turned off
the axes, every pair of 24 escalates at `1e-6`, `1e-5` and `1e-4`, and 3 of
24 at `6.25e-11`; square to the axes, none does at any width. Of the
corpus documents screened only `kitchen_sink` reaches a touching pair.

## Closed

PR 10004: the two outlines are read whole before any other reading
(`geom_brep::outline_apart::interiors`), and no witness is asked of a pair
they prove apart. Ordinals 1 and 161 each certify in one leaf at ε/16 with
the deletion.
