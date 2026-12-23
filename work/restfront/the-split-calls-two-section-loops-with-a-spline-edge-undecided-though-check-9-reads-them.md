---
id: the-split-calls-two-section-loops-with-a-spline-edge-undecided-though-check-9-reads-them
kind: issue
title: a split reads two section loops' ellipse pairs twice, and calls loops with a spline, spiric or periodic edge undecided though check 9's contact reading decides them
status: open
opened: 2026-12-23
priority: P3
cost: C
refs: [check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges]
---

`outlines_disjoint` (`crates/topo/src/splitting/section_loops.rs`) asks
check 9's contact reading whether two loops of a section meet. Where that
reads disjoint, it reads every pair with an ellipse edge again
(`edges_clear`), and answers "not disjoint" wherever an edge of either
loop is on a spiric, spline or periodic carrier
(`OutlineEdge::Undecided`). Both were needed while the contact reading
skipped those carriers. It reads all of them now (`validate::spans_meet`,
arm 6), through the same `geom_brep::curve_pair::meet`.

Nothing wrong comes out of it: the split refuses more than it must, and
reads some pairs twice.

**What would close it:** drop `edges_clear` and the undecided kinds down to
the test for a certified curve. `edges_clear`'s own rows (`edge_pair_rows`,
`far_clear_rows`) test the reader and move to `spans_meet`. Add a row: a
split whose section has a hole on a spline edge beside another hole, that
places both. The placing that follows (`nest`'s `point_in_loop`) has its
own refusal at a spline edge, so measure what the split then answers.
