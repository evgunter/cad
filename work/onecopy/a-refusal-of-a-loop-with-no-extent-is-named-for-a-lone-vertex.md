---
id: a-refusal-of-a-loop-with-no-extent-is-named-for-a-lone-vertex
kind: issue
title: The refusals of a loop with no extent are still named for a lone vertex, and "no extent" says both none and not known yet
status: open
opened: 2026-12-24
priority: P4
cost: E
---

`crates/topo/src/live.rs` `read_loop` tells three loops apart: one with
extent, one point, and one holding a self-loop whose curve has not
arrived. The refusals that a reader answers for the last two keep the name
of the one case they started from.

## Where

- `containment.rs` `PointInLoopError::LoneLoop`
- `contain.rs` `ContainError::EmptyLoop`
- `boolean/overlap.rs` `OverlapUnread::LoneVertex`
- `pcurves_rings.rs` `RingPlacementError::OuterEmpty` (one point only)
- `live.rs` `LONE_LOOP_REFUSAL`

A reader that matches on `LoneVertex` does not expect a self-loop that is
not drawn yet. Two consumers' sentences still say "a loop that is a lone
vertex" of `TouchUnread::LoneLoop`, and are right today, since only a lone
vertex reaches it: `census.rs`'s, and `editor-core`'s `eval/measure.rs`.

The type says "no extent" of both cases, though a loop that is not drawn
yet will have one. "None" and "not known yet" want two words.

## What would close it

One name for each of the two cases, used by the variants, the constant and
the module doc. The variants are public, and `pncad-py`'s `tags.rs` spells
their tags.
