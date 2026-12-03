---
id: a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart
kind: issue
title: A corner whose two edges are both on the shared cell is read on no chart: corner_of's both-shared case falls to None, so the pencil's cut caps, the grazing plane, rims crossing and a ruling across an ellipse refuse at the both-stuck return, with the plane's four walls at the vertex as their partner
status: dispatched
opened: 2026-12-03
priority: P0
cost: H
branch: embedchart/both-shared
refs: [departure-reads-no-curved-corner-off-its-shared-edge, a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading, two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic, a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order]
---


## Finding

Split out of `departure-reads-no-curved-corner-off-its-shared-edge` (its first and fourth shapes) by the re-measure on main `5e8870016` (lane `embedchart-remeasure-main-D`, branch `embedchart/remeasure-main-D` `8df5531b6`, `measure/remeasure-main-D.md`, dev profile at opt-level 1; asks logged at the at-rest door and never acted on).

`corner_of` takes exactly one wall on the shared cell: where both of the vertex's edges are shared, `(true, true)` falls to `_ => None`, so the corner is unread on every chart, plane included. Every witness refuses as `departure`'s both-stuck return at depth 0:

| Witness | Asks | Corner |
|---|---|---|
| `self_intersection_proves_injectivity::a_cap_joining_arcs_of_two_ellipses_holds_above_its_cuts_and_refuses_below` (the pencil's cut caps) | 14 (8 `f64`, 6 `Interval`) | cylinder × cut cap at the seam vertex: two ellipse arcs, both shared, at a straight angle, `one_conic` false. Bodies above the cut hold since PR 8052; every body below refuses. |
| `a_vertex_on_a_grazing_plane::the_boolean…` | 30 | the plane's two shared arcs, `one_conic` true; the cylinder holds three walls at the vertex. The test itself fails on main at `:396`. |
| `sheets_part…::rims_crossing…` | 18 | the cylinder's both-shared corner against the plane's four walls at the vertex |
| `a_ruling_across_an_ellipse…` | 4 | the same |
| `reach_cone_split` | 98 at depth 0, 4 at the floor | the plane side |
| the cone-apex build test | 6 | the plane side |

The plane's four walls at one vertex (the old row's fourth shape: `rims_crossing`, `a_ruling_across`) are in every instance this corner's partner, so they are this row.

## Relations

- EMBEDCONE's `a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading` (open, P1) is the same site on a cone. A unit here reads the both-shared case on every chart and closes that row too; coordinate with EMBEDCONE before dispatch.
- The pencil's `one_conic` false also touches EMBEDCONE's parked `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`.
- A both-shared corner where the two faces are tangent at the vertex is the lens (`a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order`), which refuses typed `SecondOrder` and is not this row: topo's `node_probe_rows::a_piece…` now exits there.
- Probed earlier (curve-corner trace, 2026-12-02): `corner_of` reading the corner, and its run read with no `past`, turns `a_ruling_across…` (17 `Embedded`); where both faces then run over the same arcs they end unparted, since `graph_of` refuses two running faces (`(Some(_), Some(_)) => return None`).
