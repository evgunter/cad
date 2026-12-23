---
id: census-point-touch-re-places-a-joined-touch-by-its-chord
kind: issue
title: the census's point-touch reading re-places a touch cross gave an end by its run, by the touch's chord alone
status: open
opened: 2026-12-20
priority: P1
cost: E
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
