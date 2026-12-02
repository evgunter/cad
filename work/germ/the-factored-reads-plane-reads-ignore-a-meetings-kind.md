---
id: the-factored-reads-plane-reads-ignore-a-meetings-kind
kind: issue
title: The factored read's plane_reads ignores a meeting's kind, so a touch on a bisector plane is split as a pierce
status: open
opened: 2026-12-01
priority: P3
cost: E
---


## Finding

From the GERM U4c review (PR 7818, note n3); the behaviour is kept from
main.

`plane_reads` (`crates/topo/src/boolean/factored_crossing.rs:373`) takes
every meeting strictly inside the span from `cross`'s answer against a
bisector plane as a root, whatever its `MeetingKind`. A `Touch` on a
bisector plane (the span tangent to the plane, so tangent to the partner
wall there) is then split as if the span pierced the partner: the edge is
cut at the touch as a crossing. What the classification then reads of
the two pieces is not traced.

## What is needed

A touch read as the planar lane reads one (split at its point and
recorded as a touch, or the typed frontier), and a row: a rim tangent to
a bisector plane inside its span.
