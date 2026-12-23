---
id: which-failures-get-a-callout-depends-on-the-window-you-came-from
kind: issue
title: which failures get a callout in the viewport depends on the window you came from, and the overflow line covers what a callout points at
status: dispatched
opened: 2026-12-22
priority: P2
cost: M
branch: ux/callouts-measured-first
pr: 9837
---

## Finding

Found by the review of PR 9798 (`ViewerBehavior::failure_callouts`,
`crates/viewer/src/pane/viewport.rs`). The viewport draws a callout beside
each failure that has room for one and says the others in one line, "and 2
more failures: …".

- **The same window shows different callouts depending on the one before.**
  Four failed fillets and one docked failure at 1420.7 by 408.4 points: three
  callouts coming from a wider window, two coming from a narrower one. Of 56
  windows, 8 differed on PR 9798's head and 2 on main.
- **The line covers what a callout points at.** Its corner is never checked
  against the callouts' anchors. At 1550 by 514, scale 1.125, the marked edge
  lies under the line and cannot be picked there. Also on main.
- For one frame after a window change the line can be painted over a callout,
  and a callout can move by a point or so on the frame after it comes to rest.
- In a very small viewport the line runs past the viewport's foot.

## Cause

A callout's size and the line's are learned by drawing them, so they are kept
from the last frame, and a wrong one is corrected by drawing again.

## Fix

Lay every callout and the line out invisibly first, at the width they will
have, take the sizes, then place and draw, all in one pass. Which failures the
line names is settled inside the frame, starting from none: place, add those
with no room, measure the line for that set, and place again until nothing is
added. Nothing is then kept between frames. The line is placed by the
callouts' own rule, clear of every anchor.

Four tests that fail today are on the branch
`ux/still-callouts-reviewer-tests`.
