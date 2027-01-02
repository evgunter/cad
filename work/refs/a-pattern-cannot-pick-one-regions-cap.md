---
id: a-pattern-cannot-pick-one-regions-cap
kind: issue
title: A name pattern cannot pick one region's cap: every letter of a word matches Cap at an end
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Filed by NEWVERBS (`newverbs/profile-regions`, PR 10225).

## What

A profile of several regions sweeps to several caps at each end, and a
cap's name says which region it closes: `Cap(end, region)`, the region
named by the step that opens its outer loop. A `SegPat`
(`crates/editor-core/src/names/select.rs:581`, `level_matches`) reads a
segment's tag, its side (`side_of`, `:346`) and the names inside it, and
nothing else. So `SegPat::tag(SegTag::Cap).side(CapEnd::End)` over an
extruded word matches every letter's top, and no pattern matches one.
A rim's or a wall's profile piece (`RimEdge(end, piece)`, `Lateral`) is
unread in the same way, and was before.

A selection by name, or by a geometric predicate, still picks one
letter's cap.

## Owed

Whether a pattern constrains the authored step a role cites, for a cap's
region and a piece alike, or whether naming the face is the answer.
