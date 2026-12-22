---
id: the-planar-loop-walk-reads-an-ellipses-unplaced-reading-as-off-the-edge
kind: issue
title: The planar loop walk reads an ellipse arc's unplaced reading (ConicHit::Unsettled) as off the edge, where a spiric's or a spline's refuses Uncrossable
status: open
opened: 2026-12-10
priority: P3
cost: E
---

Found in the review of PR 8919 (lane `inside/region-arc-unsettled`), as
the sibling of
`work/inside/region-ray-exhausted-folds-an-arcs-unsettled-reading.md`.

## What

`splitting::containment`'s planar loop walk reads each edge's contact
(`LoopEdge::contact`): a conic's `ConicHit::Unsettled` becomes
`EdgeContact::Unread`, and the boundary pass refuses
`PointInLoopError::Uncrossable` for an unread spiric or spline, but
passes an unread conic as off the edge (the `pieced` match beside
`(OffEdge::Off | OffEdge::Unread, _) => {}`). An unplaced reading is
not a reading that the point is off the arc.

## Reach

The same arm PR 8919 measured as unreached: a circle's span walk never
runs, and an ellipse's refusal surfaces only where the carrier reads
the point on at a foot the span's ends read past, which the end rule
reads at an end first. 300 000 random thin-ellipse readings gave no
`Unsettled`
(`splitting::containment::tests::no_thin_ellipse_reading_measured_is_unsettled`,
`#[ignore]`d, with its run command). So no wrong answer is known.

## The repair

Read an unread conic as the walk reads an unread pieced arc: refuse
`Uncrossable` with the edge, which needs an ellipse carrier word for
`UncrossableCarrier`. Do it together with the region door's
`circle_edge_hit`, which folds the same arm into the walk's exhaustion,
so the two doors route it alike.
