---
id: two-segments-meeting-is-refused-ahead-of-a-later-end-that-meets
kind: issue
title: whether two segments meet is refused at the first end in band, ahead of a later end that decides they do
status: open
opened: 2026-12-25
priority: P3
cost: E
---


`line_segments_meet` (`crates/topo/src/census.rs`) asks whether two segments
no body holds meet. It reads the four pairs of ends, then each end against
the other segment's interior, then the two interiors, and it returns the
first reading that the band could not call. A later reading that decides a
meeting would answer `true` whatever the earlier one is, so an end in band
of one end refuses a pair that another end touches.

Its one caller is the loft's (`crates/sweep/src/loft`), which then refuses
as undecided what it could refuse as a meeting. So no wrong answer comes of
it, and the refusal names a lesser reason.

Owed: read on past a refusal, answer `true` on any decided meeting, and
hand on the first refusal only where none is decided (`geom_core::ladder::climb`,
or the kept list that the function already has). "Apart" needs every reading,
as now. PR 11045 changes the interiors' reading in the same function, so this
follows it.
