---
id: a-filled-corner-is-parted-edge-by-edge-on-planes-alone
kind: issue
title: Two faces near more than one shared edge are parted edge by edge where both are planes; a curved pair in that shape is not read
status: open
opened: 2026-12-24
priority: P3
cost: C
---

## The gap

`injective::parted_edge_by_edge` parts two faces near more than one shared edge
where one fills a corner of the other in one plane. It reads planes alone. The
same shape on one cylinder, a corner between a ruling and a rim's arc with its
filler on the same wall, is left to the other separators.

A curved face's piece is read on its chart, where a side may lie on an edge by
the chart and not by the edge's own line, and the argument for the reading rests
on the piece's side lying on the edge.

No body is known to ask for it. PR 10264's `parted_at_one_edge` certifies the
cells that meet along one of the two edges, on any surface; what it leaves is a
cell pair in which both hold a stretch of both.

## Next

Once PR 10264 is on the gate, look for a refusal at such a corner on a
cylinder. If there is none, close this row.
