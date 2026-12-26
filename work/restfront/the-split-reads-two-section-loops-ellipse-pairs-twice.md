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
That reading now covers them (`validate::spans_meet`, arm 6), through the
same `geom_brep::curve_pair::meet`. The answer is the same; the cost is
paid twice.

**2026-12-26:** the answers were not the same. Check 9 read two arcs of one ellipse
that stand apart as clear, and `edges_clear` did not, so a bore with a web across it
could not be split by a plane that leans
(`work/cleavetail/a-bore-with-a-web-across-it-is-not-split-by-a-plane-that-leans.md`).
The split no longer reads an ellipse pair again: what check 9 reads
(`validate::reads_carrier`) it takes at its word. `edges_clear` stays for a pair with a
spiric or a spline, which check 9 does not read, and its rows with it.

**What was asked:** drop `edges_clear`, and move its own rows
(`edge_pair_rows`, `far_clear_rows`), which test the reader, to
`spans_meet`. An edge on a carrier that
`validate::reads_carrier` leaves out stays undecided here
(`OutlineEdge::Undecided`), and that list should then be the one function
too.
