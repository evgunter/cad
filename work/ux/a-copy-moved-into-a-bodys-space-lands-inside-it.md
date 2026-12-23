---
id: a-copy-moved-into-a-bodys-space-lands-inside-it
kind: issue
title: a part's copy moved into another body's space stands at that space's origin, inside the body, and the faces they share tie so neither can be picked
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


## Finding

Split from `a-mate-reads-as-unpicked-once-it-lands` (ux/mate-picks, on
the same drive). The setup: `pin.pncad` (a circle extruded, Add to the
product) is added to `plate.pncad` (a rectangle extruded), and both
extrudes are 3 mm. Add part puts the copy into a fresh space of its own
by the identity bundle (README, "A new body lands unplaced": `new_space()`
and `editor_core::stand`), so the first mate between the copy and the
plate is held over two spaces, and the recourse is `Into the space of
"Extrude 1"`. Picking the plate as `into` first (`pick a body`) does
the same: the copy keeps its numbers (every slide `0`), so it stands at
the plate's origin with its end cap in the plate's end cap. The next
pick there refuses:

> the hit test refused: hit test: the ray is tied between the end cap
> of "Extrude 1" and the end cap of node 8c29fb8e1f17, so the pick
> names neither

DESIGN (Remaining, "Picking back-references") makes that refusal the rule:
crossings the band does not order are a tie, refused when they name
several faces, and "nothing else decides a pick". The author has to
type a slide to lift the copy clear before a mate can be picked.

Also seen on the drive: the copy's own space reads in the graph as
`Space d2753aaf77cf`, unlabelled, and `nodes` lists it as `NoResult`
(the story-side half is the windmill story's sweeps, which now leave a space's row out).

## Fix

Each of these is a choice nothing ratified settles:

- Add part could put the copy into the space the author is working in
  (or let the first mate's `to` decide). This changes the README
  clause that a part lands in a `new_space()` of its own.
- A target change could keep the copy where it is drawn rather than
  keeping its numbers. That changes the README clause "A target change
  keeps every value's number".
- The placement editor could break a tie between the copy and another
  body by the seat it fills (the copy's face fills `on`). That is an
  exception to DESIGN's "nothing else decides a pick".
