---
id: a-word-cannot-be-engraved-or-embossed
kind: issue
title: no text: a word cannot be engraved or embossed from a font
status: open
opened: 2026-12-23
priority: P0
cost: H
design: true
refs: [a-word-sketched-as-one-profile-refuses-multiple-outer-loops, a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it]
---

There is no text verb. A label is made by drawing each letter's outline
by hand and extruding and cutting it separately, as the tour's tilted cut
does for C, U and T (`demos/tour/src/curvedcut.rs`).

## What it takes

- **Outlines from a font.** A glyph's curves are quadratic or cubic
  splines, and a profile has lines and arcs. Either the outline is fitted
  with arcs, which needs nothing new, or it waits on SPLINEWALL's
  `a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it`.
- **A word as one operand**:
  `a-word-sketched-as-one-profile-refuses-multiple-outer-loops` (PROFILE).
- **What a document records**: the string, the font (a file, a bundled
  one, or its outlines copied in, since a replay must not depend on the
  machine) and the size.

## Done when

A word set in a font can be engraved into a flat face and embossed on
one, from Python and the viewer, and replays the same on a machine
without the font.
