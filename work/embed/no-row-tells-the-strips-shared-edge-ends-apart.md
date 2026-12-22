---
id: no-row-tells-the-strips-shared-edge-ends-apart
kind: issue
title: No row tells a strip's shared edge's two ends apart: a grown rectangle holding the cell and the edge's first end only leaves every row green
status: open
opened: 2026-12-06
priority: P3
cost: M
---



## Finding (embed/wedge-clears review, 2026-12-06)

`injective::strip_rect` (`crates/topo/src/injective.rs`) grows a piece's
rectangle to the hull of the cell and both ends of the shared line
edge. The reviewer's mutant A1 changes this to the cell and the edge's
first end only:

    for t in [*t0, *t1] {   →   let _ = t1; for t in [*t0] {

Under it all 27 of the branch's rows stay green, and so does the fast
set. So no row needs the edge's second end in the grown rectangle.

**What a row would need.** A setting where the part of the edge between
its first end and the cell decides the strip's reading. One way is the
far-corner body (`tongue_rows/rows.rs`, `the_far_corner`) with its far
corner beyond the edge's second end. Another is the same body with the
edge stored the other way.

**Why a pose does not do it.** The edge's carrier is re-described as its
two planes' intersection (`describe_as_intersections`), so which end is
first follows from the faces, not from the corners' order. A rigid turn
keeps it. A reflection reverses it relative to the corners: the
finished body `mirrored`, as `revolved_notch_bodies` does, then asked
through `AtRestBody::geometric`. Not tried within the fix pass's
timebox.
