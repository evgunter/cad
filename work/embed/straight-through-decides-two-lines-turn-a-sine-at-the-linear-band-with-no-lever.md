---
id: straight-through-decides-two-lines-turn-a-sine-at-the-linear-band-with-no-lever
kind: issue
title: straight_through decides two plane lines' turn, a sine of their unit directions, at the linear band with no lever
status: open
opened: 2026-12-21
priority: P3
cost: E
---


`straight_through` (`crates/topo/src/injective.rs`) reads whether a
corner's two plane line walls lie on one line through the vertex as
`|d_l × d_m|` of the two carriers' unit directions, not decided off zero
by `interval_sign_as(turn, SELF_INTERSECTION_CORNER, band)`. That is the
sine of their turn, dimensionless, decided against the linear band as
if it were metres. D4 asks a dimensionless quantity to cross through a
named lever (`docs/predicate-dimension-audit.md`, the
`self_intersection_corner` row, which now records it).

The reading only routes: a corner read straight is left to the walk.
So the threshold is a turn of about `ε` radians whatever the edges'
length, where a lever (the shorter edge's length, as `curves_lean` uses
its chords) would hold the far ends within the band. No row shows a
verdict move on it. Found while sweeping the audit's
`self_intersection_corner_*` rows for PR 9703; the five same-line
predicates are `embedchart`'s `the-same-line-predicates-are-five`.
