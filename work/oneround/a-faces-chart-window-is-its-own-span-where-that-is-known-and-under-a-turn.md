---
id: a-faces-chart-window-is-its-own-span-where-that-is-known-and-under-a-turn
kind: issue
title: A periodic face whose extent is known and under a turn takes the canonical full turn as its chart window, so a copy of it can meet its own window
status: open
opened: 2026-12-18
priority: P2
cost: M
design: true
parent: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
refs: [9588, is-one-value-per-line-at-rest-needed-by-any-reader, a-value-moved-by-whole-turns-is-a-count-and-its-stored-value]
---


Found by the corner fork behind PR 9588 (round 4 and 5, 2026-12-18;
`analysis/design-fork/oneround-corner-readings`), on the cut rod ∪
right-angle stub, mirrored.

**What happens.** Face 5v1 is a half-cylinder whose extent on u is
`[π, 6.283185307179588]`. Its chart window is the canonical turn
`(0, 6.283185307179587)`, which does not hold the extent: the last ulps of
the face are in the window only as a copy at its start. The cylinder
branch falls to `full_turn()` when `bounded_chart_window` gives no u,
although `clearance::window_of`'s comment says a narrower window "would
leave part of the face outside its window". With its own span as its
window, the face would never see `u ≈ 0`, and no copy question would
arise.

**Why it matters.** Both designers expect a class that only this answers,
for faces that can take their own span: a seam line stored past the seam
whose corners' joint enclosures do not reach back across it. Then the
extent's end is a point certainly past the seam, and the face meets itself
across the window's ends. That is natural geometry, for example a cylinder
cut along its seam meridian in a moved pose. Main's `chart_slack` hides it.
A cone, or any face that reaches a singular point, takes the canonical turn
(why is unchecked). There the turn count
(`a-value-moved-by-whole-turns-is-a-count-and-its-stored-value`) is the
answer, not the window.

**The question.** Should a face whose extent is known and under a turn take
its own span as its window? And why do this half-cylinder and every cone
take the canonical turn today? If the corner-readings unit's tally reaches
the class above, this row is raised to that unit's band.
