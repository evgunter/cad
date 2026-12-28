---
id: census-point-touch-re-places-a-joined-touch-by-its-chord
kind: issue
title: the census's point-touch reading re-places a touch cross gave an end by its run, by the touch's chord alone
status: closed
opened: 2026-12-20
priority: P1
cost: E
closed: 2026-12-25
branch: censusread/joined-touch
pr: 11088
---


Found by the SPLICE `one-owner-of-an-end` lane's sweep (2026-12-20) for readers that decide what a span's end owns by an instrument of their own.

## What

`topo::census::point::edge_face` reads an edge-face point-touch record through `curve_face::cross`. Where the pose's touch is a meeting the end rule gives an end by its run (`OnSpan::Joined`), it reads the touch again at its own parameter by the span's chords alone (`Span::place_param`): a touch it places inside the span is recorded at its own point (`Touch::At`), one at an end or past it is stale, and a chord in the gap escalates.

The end rule (C5's curve × face clause; `curve_pair::Span::place_root`) gives that touch to the end: it is the end's meeting, whatever its chord. Reading it at its own place by chords is the re-reading SPLICE deleted from the planar lane, the bisector planes and the covered posture (`curve_face::own_place`, gone in the same PR). Here it records a touch inside the span that `cross` says no point inside the span holds.

## Where

- `crates/topo/src/census/point.rs`: `edge_face`, the `OnSpan::Joined` arm of the `Pose::Tangent` match.

## What to decide

Whether a joined touch is the end vertex's here (stale as an interior record, as a touch `cross` places at an end by its chord is), or whether the record names something the end rule does not cover. Not measured: which bodies reach the arm.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  it is a second reading of what an edge's end owns, and it contradicts
  the end rule's.

## Closed (2026-12-25)

A joined touch is its end's, so an edge–face record of it is stale. C5
settles it: the end owns what its run joins, and where the face's boundary
crosses the run the span is split there and each piece's end owns what its
own run joins (Ev, PR 10433). A root joined to both ends inside the span is
neither end's, and `cross` answers it inside, so it never reached the arm.

**Which bodies reach it.** An edge that touches a face many ε before its end,
its end still within ε of the face: a slab's straight edge under a ball, and
a tilted disc's rim on a slab beside the rim's seam. The rest of the census
already read them by the rule. It asks for the vertex–face contact where the
end is over the face, and for the edge–edge one where the end is past the
face's edge. Either alone completes the record, and it never asks for the
edge–face one. That record was confirmed all the same, wherever the touch
itself lay inside the face.

**Which operations wrote it.** A union, where its output join dissolved a
vertex that touched a face and the joined arc's own end was within ε of that
face: the carry put the vertex's record on the arc by lineage and read
nothing, though the end's own record was there. The carry now reads a touch
on a cell that a join or a merge grew, the cell's own touches among them, and
lands it on the cells that own it, for every operation that states a lineage
(`crates/topo/src/boolean/records.rs`, `landings`) and for the boolean's
vertex groups (`ops.rs`, `carry_rows`). A subtraction and an intersection
that cut the arc inside its run confirmed it on main too. They read the
pieces, and lose it now that the reading is right. The vertex's record stays
in each case.

Rows: `crates/sweep/tests/point_touch_records.rs`.
