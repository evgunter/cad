---
id: a-press-that-lands-a-typed-number-misses-the-button-under-it
kind: issue
title: A press that lands a typed number misses the button it was made on, which moves down as the field lets go
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/number-fields
closed: 2026-12-23
pr: 9997
---

## Finding

From the full review of PR 9782, on that branch and on its base alike. In
the Properties pane, type a number in a field of a selected profile and,
without Enter, press "Draw on…". The first press lands the number and
opens no tool; only a second press opens it. The button moves down 21 pt
for one frame as the field loses the keyboard, so the press comes down on
the button and its release does not.

The pane holds its rows still for what a block above the pointer gains or
gives up (`crates/viewer/src/pane/hold.rs`, `settle`), and here a row
still moved between the press and the release. Which block grew, and why
the hold did not take it up, was not traced; GUI-DESIGN's rule is that
nothing moves under a resting pointer.

## Done when

One press on a button under a field being typed in both lands the number
and does what the button says, driven with the press and the release on
separate frames, and what moved is held as every other row is.

## Closed (2026-12-23)

PR 9997. The press was missed because the button was grey when the release came:
a number still landing counted as something that leaving would lose. It does not
now. A number field also lands its text when the button goes down, so what the
release does is worked out from the document that has the number.
