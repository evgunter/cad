---
id: a-failure-callout-jumps-as-the-view-moves
kind: issue
title: a failure callout can cross the viewport in one frame as the view moves, a docked one included
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---

## Finding

Found by the `ux/still-callouts` lane under PR 9837, which halves it at
1280×700 and does not end it. `place_each`
(`crates/viewer/src/pane/viewport.rs:952`) puts each callout in the free
place nearest the one it wants, from nothing each frame. As an anchor
passes, the nearest free place can change from one side of the viewport
to another, so the callout does too. A docked callout says no point of
the picture, yet it makes way for the anchors as well.

**Measured**: the starting plate with fillets of 10 m on its lateral
edges and extrudes of no length, 1000 frames for each cell (five pans of
120 steps, 1 mm a step, and two orbits of 200 steps, 0.03 rad a step),
in a debug build with the pointer still. Jumps of over 100 points in one
frame, PR 9837's code against main's before it, and the callouts drawn a
frame:

| Fillets + extrudes | 1280×700 | 1600×1000 | 900×500 | 700×420 | 460×700 |
|---|---|---|---|---|---|
| 2+5 | 77 / 120 (4.9 / 6.8) | 48 / 52 (7.0 / 7.0) | 5 / 23 (1.0 / 3.0) | 1 / 10 (1.0 / 1.8) | 2 / 0 (1.0 / none) |
| 4+5 | 47 / 112 (2.9 / 7.7) | 154 / 158 (8.7 / 8.7) | 5 / 18 (1.0 / 3.0) | 1 / 11 (1.0 / 1.6) | 2 / 0 (1.0 / none) |
| 3+2 | 55 / 75 (3.8 / 4.7) | 36 / 35 (5.0 / 5.0) | 5 / 23 (1.0 / 2.4) | 1 / 10 (1.0 / 1.6) | 2 / 0 (1.0 / none) |
| 4+0 | 47 / 61 (2.9 / 3.4) | 52 / 55 (3.9 / 3.9) | 5 / 20 (1.0 / 1.3) | 1 / 1 (1.0 / 0.7) | 2 / 0 (1.0 / none) |
| 4+6 | 47 / 112 (2.9 / 8.3) | 154 / 221 (8.7 / 9.6) | 5 / 28 (1.0 / 2.9) | 1 / 11 (1.0 / 1.6) | 2 / 0 (1.0 / none) |

Of PR 9837's jumps, 14 with 2+5 and with 4+5 at 1600×1000 and 17 with
2+5 at 1280×700 are of docked callouts, the farthest 311 points. The
farthest jump of any callout is 867 points, with 3+2 at 1600×1000.

## What a fix keeps

- A docked callout moves aside for an anchor only as far as it must, and
  never across the window in one frame.
- The same document, window, scale and view draw the same picture, by
  every route: nothing about the layout is kept between frames.
- No callout covers another, the overflow line, or the point of a callout
  drawn.

**Tried and left out**: placing the anchored callouts in the list's order
instead of top to bottom, so two anchors that cross do not trade turns.
It takes 47 to 46 with 4+5 and 77 to 68 with 2+5 at 1280×700.

## Read 2026-12-26 (nothing run)

Does the cause named here still stand in the code? Yes, but the function has
changed under the table, so the counts want taking again. `place_each`
(`crates/viewer/src/pane/viewport.rs`) now keeps callouts off each other's
leaders and has been re-searched (the `review_10171` tests beside it compare
it with the search before).
Three things in it can change by a step while the view moves smoothly:
- the nearest free place changes sides (the cause above);
- the order: anchored callouts are sorted by the top of the place they want,
  and each stands off the callouts and leaders placed before it;
- the rank: a callout whose point leaves the view turns from `Stands::Over`
  to `Stands::Docked`, so it wants the corner instead of its anchor.
A docked callout still makes way for anchors: `taken` starts with the square
about every anchor, before any callout is placed, docked ones included.
The third is a jump by design as the code has it. Whether the table counts it
was not looked at.
