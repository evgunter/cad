---
id: beside-a-corner-found-first-the-walk-refuses-where-the-corner-is-the-answer
kind: issue
title: Beside a meeting it has already found, the curve-pair walk refuses pieces that hold that meeting alone, at f64 and over a box
status: closed
opened: 2026-12-25
priority: P2
cost: M
branch: boxfinish/a-boxed-lofts-copies-census-as-the-nominal
closed: 2026-12-25
pr: 11002
---

**Tier: DUAL, letter M** (the BOXFINISH orchestrator): the walk is under every Boolean and every census
with a spline or spiric edge, and a wrong rule there loses a meeting in silence.

`curve_pair::walk` finds the meetings at the spans' ends first, and then cuts the spans into pieces. The
pieces about a found meeting cannot be told apart, so the walk cuts them until it may stop, polishes a pair
and reads it. That pair is the found meeting again, or nothing beside it, and the reading may still refuse:

- Over a box, a side as uncertain in length as the box reads its far end that wide. The polished pair then
  stands off the corner it began at, no window clears it, and the budget is spent on the pieces beside it.
- At `f64` a pair that leaves the meeting at a slight angle is cut until the budget is spent, or stops at a
  gap in the band.

## Measured on main

- `answered_rows` asked of main's walk at `2154c9bc09`: five of the rows on whole pairs refuse. Four are corners
  and joints over a box of up to `± 0.1`, and one is a straight spline crossing a line at `Interval`.
- At `c499183292`, 112,000 readings of drawn pairs (the review's draws, `review/walk-answers`), ε 1e-9: 8,888 that
  main refuses are answered. None that main answers is lost.

## Cured

A meeting already found answers for its own stretch (`curve_pair::walk`'s docs, "A found meeting answers
for its stretch"): where its window over two pieces is proved, every pair of them within the band is
joined to it within the band, so the pieces are settled and nothing beside it is polished.

Only a meeting at a span's end or proved to stand at its root answers. A witness is polished to its root first
(`walk`, "A meeting stands at its root"): the first form of this let one answer from where it was found, and
handed out a crossing up to `8.4e-4` m from its place (the review of PR 11002).

## What is left

- `a-bent-corner-refuses-over-a-box-a-tenth-of-its-side`.
- `a-stop-refused-before-the-crossing-beside-it-is-found-stays-refused`.
