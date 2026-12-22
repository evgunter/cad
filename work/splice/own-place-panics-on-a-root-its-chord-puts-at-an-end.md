---
id: own-place-panics-on-a-root-its-chord-puts-at-an-end
kind: issue
title: curve_face::own_place is pub and panics (unreachable!) where the root's chord reads it at an end; it re-reads place_param instead of taking place_root's reading
status: closed
opened: 2026-12-02
priority: P3
cost: E
closed: 2026-12-21
pr: 9688
---


Filed by the SPLICE orchestrator, from its read of PR 7920's fix pass 2 (head `fbf72402`).

`geom_brep::curve_face::cross::own_place` (`cross.rs` ~170) is `pub`. It calls `span.place_param(t, band)` afresh on the root and `unreachable!`s on `Place::End`, on the premise that "a run joins only a root its chord puts at none" (`Span::place_root`). That premise holds for every caller in the tree: each one builds `OnSpan::Joined` from `place_root`'s reading under the same band. But nothing in `own_place`'s signature carries the premise, so a caller with any other root and band panics in library code, where DESIGN's fail-loud wants a typed refusal.

## Done when

`own_place` takes the reading `place_root` already made (its `RootPlace`, or the `Joined` meeting itself) rather than re-reading the chord, so that the `End` case cannot be represented. Or, failing that, it returns a typed invariant refusal.

## Closed

Moot, 2026-12-21: PR 9688 (`one-owner-of-an-end`) deletes `curve_face::own_place` with the types only it used. No reader re-places a root `place_root` gave an end: a joined meeting is its end's, and `factored_crossing`, the planar lane and the covered posture read it at that end.
