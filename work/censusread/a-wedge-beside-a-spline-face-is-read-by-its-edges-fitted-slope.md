---
id: a-wedge-beside-a-spline-face-is-read-by-its-edges-fitted-slope
kind: issue
title: A spline edge beside a spline face is read by its own fitted slope, at a vertex, inside it and in its wedge
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by reading, 2026-12-25 (CENSUSREAD, `edge-direction-error`), while
merging the two-faces direction with main's sheet proof. **No body shows a wrong
answer yet.**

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
planes says their direction, whatever is known of the faces.

## What it can get wrong

- *At a corner or inside an edge*, what a sheet does beside the edge is read off
  the slope to first order. A pocket of a block that has one spline face, whose
  edge sags out through the block's bottom and whose slope is fitted upward,
  reads as a touch and passes; one that arches inside, fitted downward, reads
  as a crossing. Both are `census::fitted_slope_rows`' keels, with a spline for
  one of the two floors. Main reads every spline edge so.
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
  (`star::Departure::is_fitted`), and no test there changes.

## Done when

- First, a body: a keel of `fitted_slope_rows` with a spline floor, sagging and
  arching, that is read the wrong way.
- The direction is `n₁ × n₂` where a spline face is beside the edge too, that
  face's normal read at the edge's image, with a bound on the error from its
  certified net, or the reading is undecided.
- The bodies of the loft file above still pass.
