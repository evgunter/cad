---
id: a-tube-whose-ends-are-one-curve-on-two-nets-reads-as-open
kind: issue
title: spline_net_opens reads the net, so a tube whose two ends are one curve under other weights reads as having no period
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the review of [PR 10489](https://github.com/evgunter/cad/pull/10489).

## What

`geom_brep::spline_net_opens` (`crates/geom-brep/src/pcurve_cache.rs`)
calls a channel open where some control point of the net's first row (or
column) is decided apart from the matching one of its last. Two rows of
control points can differ and still draw one curve, point for point at
equal parameters: a factor common to a rational curve's numerator and
denominator moves no point of it and changes its control points. The
reviewer built a tube whose last column is its first times such a factor,
of weights (1, 1.5, 2), which is `1 + t` in degree 2. Its sides meet to
1e-16, so its chart has a period, and it reads as open:
`merge_faces::simply_connected` answers yes of it, and
`spline_net_closes` answers no.

Where the two rows' weights are proportional the reading is right: the
rows then share one basis, in which a curve has one row of control
points.

## What is read after

The merge's only use of the answer is to let a run close through its
same-face edges. After any such kill it reads the survivor's outline in
the chart (`merge_group`'s role pass), where an edge along the tube's
closure has its two halves on two sides. That reading keeps such an edge
on a sheet that meets itself along part of one side
(`an_edge_where_an_open_net_meets_itself_stays`); no row holds it on
this tube.

## Owed

A row that merges this tube cut in two, and either that reading shown to
hold it or `spline_net_opens` answering only where the rows' curves are
decided apart: at a row's two ends, which are points of its curve, or at
any control point where the two rows' weights are proportional.
