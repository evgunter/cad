---
id: a-wedge-beside-a-spline-face-is-read-by-its-edges-fitted-slope
kind: issue
title: A body that crosses itself passes tier 3′ where the edge at the touch lies beside a spline face, since the edge is read by its own fitted slope
status: closed
opened: 2026-12-25
priority: P0
cost: M
closed: 2026-12-26
pr: 11499
branch: censusread/spline-face-direction
---

Found by reading, 2026-12-25 (CENSUSREAD, `edge-direction-error`), while
merging the two-faces direction with main's sheet proof. The first body was
built by a review of PR 11070, 2026-12-26.

## The body

A block with a blind pocket whose V-shaped floor has one keel edge, both ends of
it on the block's bottom and on the record. One of the two floors is a rational
net on the very cylinder that it replaces. The keel is a spline within ε of its
true curve, and leaves its ends at a slope that the fit adds.

| Keel | slope fitted | true | read |
|---|---|---|---|
| sags out through the bottom | true, or down | crosses itself | `BoundaryCrossesItself` |
| sags out through the bottom | **up** | crosses itself | **passes** |
| arches inside the block | true, or up | only touches | passes |
| arches inside the block | **down** | only touches | **`BoundaryCrossesItself`** |

Main reads the same six (ε 1e-9). With both floors analytic all six are right.
They are read right at all three ε by
`census::fitted_slope_rows::a_pocket_on_a_spline_floor_that_sags_through_its_block_crosses_itself_f64`
and its twin that arches.

## The reading

`ground::edge_direction` in `crates/topo/src/star/ground.rs` says which way a
spline edge runs: along the line that its two faces' tangent planes share, with
an error. It is asked at a vertex the edge leaves (`departure`), at a point
inside it (`half_edge_tangent`) and for the wedge of material at it
(`curved_edge_at`), all in `crates/topo/src/census.rs`. Where one of the two is
a spline face it says nothing, since it needs a bound on how fast a face's
normal turns and a spline face has none there. The edge's own tangent then
stands at all three, with no error. Tier 3 certifies where a spline lies and
says nothing of its slope (`crates/topo/src/link/README.md`, "A spline edge's
direction").

`census::run_sheets`, which proves the sheets apart along a run, encloses the
same tangent.

An edge along which its two faces are tangent, one between two faces of one
surface, and one at a cone's apex take their own tangent too. No line of two
planes says their direction, whatever is known of the faces:
[three-kinds-of-edge-keep-a-splines-fitted-slope-with-no-error](three-kinds-of-edge-keep-a-splines-fitted-slope-with-no-error.md).

## What it can get wrong

- *At a corner or inside an edge*, what a sheet does beside the edge is read off
  the slope to first order, as the body above shows. Main reads every spline
  edge so.
- *In a wedge*, a sheet is `n × t`, so a slope off by `δ` turns the sheet along
  the edge, to first order, and changes the angle between two sheets by the
  order of `δ²`. A slope some tens of degrees off can read two wedges that rest
  as overlapping, or the other way.

It cannot be refused instead: every loft that touches itself, or the block it is
cut from, at a corner is read so, and is sound
(`crates/sweep/tests/a_corner_of_a_loft_only_touches_its_own_solid.rs`).

- *At a corner that the Boolean or the splitter cuts*, since 2026-12-26
  (`splitdoor/corner-directions`), which reads this same home: an edge beside a
  spline face still bounds its corner's sectors by its slope. Refusing there
  instead fails 71 of the 85 slow tests of `topo` and `sweep` that cut such a
  corner, lofts split, joined and cut. The reader of a spline face's crease does
  take such an edge as one whose direction is not known
  (`star::Departure::by_slope`), and no test there changes.

PR 11499 reads a spline face's normal too, and is to land together with PR 11070
([the-spline-direction-and-the-sheets-proof-land-together](the-spline-direction-and-the-sheets-proof-land-together.md)).

## Done when

- A row reads all six right, or leaves them undecided.
- The direction is `n₁ × n₂` where a spline face is beside the edge too, that
  face's normal read at the edge's image, with a bound on the error from its
  certified net, or the reading is undecided.
- The bodies of the loft file above still pass.

## How it closed

The direction beside a spline face is `n₁ × n₂` too, the spline's normal read at
the edge's image, with the error from the measured distance off the chart and
the certified arm of its net, short of any crease
(`ValueLanes::chart_arm_short_of_creases`). An edge that is a row of both its
faces' nets runs as the rows do. `run_sheets` parts the sheets by their faces'
normals, about the direction that the edge's two faces share.

- *At a corner*, wrong before at ε = 1e-6, 1e-9 and 1.37e-12: a pocket on a
  spline floor that sags out through its block passes, and one that arches
  inside is read as crossing.
- *In a wedge*, wrong before at the same three: two solids that rest along the
  edge are read as overlapping.
- *Inside an edge*, no body shows a wrong answer. The sector of a spline face
  there is unread before the direction matters
  (`a-touch-inside-a-spline-faces-edge-is-unread`).
- *In `run_sheets`*, the slope parted two sheets that meet. Only the proof's cap
  on pairs (`MOST_PAIRS`) hid it: with the cap lifted, two solids that overlap
  are proved apart after some 200000 pairs. No body reaches it under the cap.

Left: `a-spline-edge-at-a-corner-on-a-crease-has-no-direction` (P3).
