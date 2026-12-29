---
id: the-split-reads-two-section-loops-ellipse-pairs-twice
kind: issue
title: a split reads two section loops' ellipse pairs twice, once in check 9's contact reading and once of its own
status: closed
opened: 2026-12-23
priority: P4
cost: C
refs: [check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges, a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3]
closed: 2026-12-26
---

`outlines_disjoint` (`crates/topo/src/splitting/section_loops.rs`) asks
check 9's contact reading whether two loops of a section meet. Where that
reads disjoint, it reads every pair with an ellipse edge again
(`edges_clear`). It had to while the contact reading skipped ellipses.
That reading now covers them (`validate::spans_meet`), through the
same `geom_brep::curve_pair::meet`. The answer is the same; the cost is
paid twice.

**2026-12-26:** the answers were not the same. Check 9 read two arcs of one ellipse
that stand apart as clear, and `edges_clear` did not, so a bore with a web across it
could not be split by a plane that leans
(`work/cleavetail/a-bore-with-a-web-across-it-is-not-split-by-a-plane-that-leans.md`).

Check 9 reads every carrier now, so the split takes its word on every pair.
`edges_clear` is gone, and its rows ask `spans_meet` (`validate::spans_apart`). An edge
with no certified curve still leaves two loops undecided.
