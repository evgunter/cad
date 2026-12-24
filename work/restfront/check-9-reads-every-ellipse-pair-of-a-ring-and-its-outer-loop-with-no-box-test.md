---
id: check-9-reads-every-ellipse-pair-of-a-ring-and-its-outer-loop-with-no-box-test
kind: issue
title: check 9 reads every ellipse pair of a ring and its outer loop with no box test first, so a plate of many holes pays for pairs that stand far apart
status: closed
opened: 2026-12-23
priority: P2
cost: M
closed: 2026-12-24
refs: [check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges]
---

Check 9's arm 6 (`validate::spans_meet`) hands every pair of a ring's
edge and an outer edge with an ellipse among them to
`geom_brep::curve_pair::meet`, however far apart the two stand. Two rings
are cleared by their boxes first (`validate::ring_pairs`); a ring against
its outer loop is not.

Measured by PR 10188's reviewer: about 130 µs a pair in release and
1.1 ms in debug, so a plate of 100 holes with an outline of 128 ellipse
arcs takes 57 s in debug. P2, since no shipped document is known to come
near that.

**What would close it:** a pair whose padded edge boxes
(`boxes::edge_box`, `boxes::sweep_pad`) do not meet is apart, on the
argument `ring_pairs` makes for whole rings. The test itself is a few
lines in `ring_outer_meeting`. It needs `geom_core::Bounds`, which check 9
and the shell carry and the split does not: its doors reach the same
function through `section_loops::outlines_disjoint`, so the bound, with
its `// bounds:` marker and the ruling that one cites, spreads up through
`splitting/finish.rs`. The other way is for check 9 to hand the cleared
pairs in, which leaves the split's own readings unfiltered.

## Closed

`geom_brep::curve_pair::apart` reads the two edges' boxes first, and each
edge's pieces are built once for all its pairs
(`validate::RingEdge::pieces`). A pair that stands far apart costs one box
test, with no `Bounds` on check 9's scalar: the boxes are the pieces' own
control nets'.
