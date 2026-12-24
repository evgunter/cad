---
id: the-split-reads-two-section-loops-ellipse-pairs-twice
kind: issue
title: a split reads two section loops' ellipse pairs twice, once in check 9's contact reading and once of its own
status: open
opened: 2026-12-23
priority: P4
cost: C
refs: [check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges, a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3]
---

`outlines_disjoint` (`crates/topo/src/splitting/section_loops.rs`) asks
check 9's contact reading whether two loops of a section meet. Where that
reads disjoint, it reads every pair with an ellipse edge again
(`edges_clear`). It had to while the contact reading skipped ellipses.
That reading now covers them (`validate::spans_meet`, arm 6), through the
same `geom_brep::curve_pair::meet`. The answer is the same; the cost is
paid twice.

**What would close it:** drop `edges_clear`, and move its own rows
(`edge_pair_rows`, `far_clear_rows`), which test the reader, to
`spans_meet`. An edge on a carrier that
`validate::reads_carrier` leaves out stays undecided here
(`OutlineEdge::Undecided`), and that list should then be the one function
too.
