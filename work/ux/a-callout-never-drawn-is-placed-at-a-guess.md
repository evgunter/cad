---
id: a-callout-never-drawn-is-placed-at-a-guess
kind: issue
title: a failure callout that has room can stay in the overflow line, because one never drawn is placed at a guessed size, and no callout is drawn in a viewport narrower than 442 points
status: closed
opened: 2026-12-22
priority: P2
cost: M
pr: 9837
branch: ux/callouts-measured-first
closed: 2026-12-23
---

## Finding

Found by the `ux/still-callouts` lane while making a still frame take one
pass (`a-failure-callout-re-measures-every-frame`). `failure_callouts`
(`crates/viewer/src/pane/viewport.rs`) places each callout by the size it
was last drawn at, and one never drawn by `CALLOUT_UNMEASURED`, 420 by
120 points. A callout with no place is not drawn, so it is not measured,
and is placed by the same guess on every later frame.

- **A callout that would fit is left in the overflow line.** Four
  oversized fillets and four extrudes of no length on the plate, in a
  900×360 window: started at 1600×1000 (where all eight callouts are
  drawn and measured) and then resized, the line reads "and 7 more
  failures:"; started at 460×360, where none is drawn, it reads "and 8
  more failures:", every callout about 66 points high having been placed
  as if it were 120.
- **The other way round**, a callout whose words shrink while it is in
  the overflow line keeps the larger size it had when last drawn.
- **A viewport narrower than about 442 points draws no callout at all**:
  a callout whose words fill `CALLOUT_WIDTH` is 426 points wide with its
  frame, whatever the room, so every such failure goes to the overflow
  line, which gives its node's name and nothing of what went wrong.

## Fix

Measure a callout without needing a place for it, and lay it out in the
smaller of `CALLOUT_WIDTH` and the room.

## Closed

PR 9837. Every callout is laid out in an invisible copy first and its size
read in the same pass (`laid_out_size`, `crates/viewer/src/pane/viewport.rs`),
so none is placed at a guess or at a size it no longer has, and it is laid out
in the smaller of `CALLOUT_WIDTH` and the room: at 460 by 700 points a callout
is drawn, where there was none.
