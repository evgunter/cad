---
id: add-a-mate-opens-its-row-with-the-kinds-out-of-sight
kind: issue
title: In a small window, add a mate opens a row whose kinds are scrolled out of sight
status: open
opened: 2026-12-29
priority: P3
cost: E
---

## What

In a window of 1400 by 900 the placement editor of a copy with six numbers
fills the pane. "add a mate" is at its foot, and the row that it opens grows
above it: the pane stays scrolled to the button, so the row's first line,
`mate 1` and its seven kinds, is above the edge of the pane. What is seen
begins at `remove`, `opposed`, `flush`, and nothing shows that a kind can be
chosen. In a window of 1300 high it is all in view.

A click on the picture opens the row in the same way, so whoever wants a
`pivot` of two rims has to scroll up to find it.

Found by driving the panel for `a-pivot-and-a-flat-make-no-finer-pose`.

## Done when

A row that is opened shows its whole self, its kinds first, or as much of it
as the pane holds.
