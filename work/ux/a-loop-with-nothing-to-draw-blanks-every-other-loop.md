---
id: a-loop-with-nothing-to-draw-blanks-every-other-loop
kind: issue
title: viewer: a loop that has nothing to draw yet blanks the preview of every other loop in the profile
status: open
opened: 2026-12-22
---


Found by `ux/unclosed-chain`, while drawing an outline one row at a time.

`sketch::preview` answers one `Result` for the whole profile. A loop that
draws nothing makes it an `Err` (`preview_replayed`,
`crates/viewer/src/sketch.rs:1879`), so every other loop's drawing goes
with it. A person with a finished outline who starts a second loop (a
hole, say) writes its `at` row, and the outline vanishes from the
viewport until the new loop has a side with both ends written. For
filleted sides that is five rows later.

The pane says why ("nothing is drawn until every loop has a side with
both its ends written"), which names the behaviour and does not excuse it.

**Shape of a fix.** Each loop carries its own answer: a loop that draws
nothing is a `PreviewLoop` with no points and its refusal, beside the
loops that draw. `LoopEnd` already says why a loop is short. What needs a
look is every reader that takes `points` as non-empty.
