---
id: a-letter-of-curves-is-drawn-as-its-font-states-it
kind: unit
title: A letter with curves is a profile of splines, and engraves
status: parked
opened: 2026-12-24
priority: P0
cost: M
parent: a-word-cannot-be-engraved-or-embossed
blocked_on: [a-spline-segment-extrudes-to-its-exact-wall, a-sketch-holds-text-in-a-font-that-the-document-carries]
---

A real font's letters are quadratic and cubic splines, and `[surfaces]`
has them built as they are, never fitted. A profile has lines and arcs
today, so a spline segment and its extruded wall come first
(`a-profile-holds-a-spline-segment-and-validates-it`,
`a-spline-segment-extrudes-to-its-exact-wall`). Then a face with such walls has to be cut into a
flat face and joined to one.

**Overlapping outlines within one word are one filled region**, by the
font's rule (nonzero winding), and this unit builds that union, in the
plane, for straight and curved outlines alike. Two letters that overlap
are common in a real font (joined scripts, tight kerning), and one letter
is often drawn from strokes that cross. Until then two contours of a word
that meet refuse, naming the letters, and so does a contour within
another that turns the same way: the font's rule fills it, and a profile
would read it as a hole.

**This is the long pole of text**: every common font waits on it, and
the segment waits on PLANAR's pair reader.

**Review: single, full; letter M**, repriced when its blockers land.
