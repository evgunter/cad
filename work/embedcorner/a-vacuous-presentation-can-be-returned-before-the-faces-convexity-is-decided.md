---
id: a-vacuous-presentation-can-be-returned-before-the-faces-convexity-is-decided
kind: issue
title: A presentation's Vacuous answer can be returned before the face's convexity in the cell is decided: nothing but a hand-kept list keeps present_plane's and present_chart's Vacuous returns behind their frame's decisions
status: open
opened: 2026-12-13
priority: P3
cost: M
---


## Finding

From the review of `embedcorner/strip-middle` (PR 9056, style 9). The
rule the strip's end and middle keep is that a reading decides the
face's convexity in the cell (each corner convex, each cap's lean and
rise, each line's span over the reach) before it may answer
`Presentation::Vacuous`. PR 7334's review found it broken once: a
frame read the cell off its face side before its cap, and a fold past
a slot's far side certified
(`injective`'s `a_face_laid_over_a_slots_far_side_is_not_certified`).

The rule is held only by the order of statements and a sweep table in
PR 9056's body. `present_plane`'s `Vacuous` returns are in `along`,
`corner`, `pieces`' quadrant, `cone` and `sectors`. `present_chart`'s are
in `vacuous` and in `present_chart_in`. Neither function has a guard
that would catch a new `Vacuous` added ahead of its frame's decisions;
the hole's rows catch only the frames they build.

## One way to make it structural

`Vacuous` built only from a value that a convexity decision returns.
For example, a `Convex` token that `along`, `corner` and `pieces` get
from their leans, caps and spans, with `Presentation::vacuous(Convex)`
the only door to `Vacuous`. A reading then cannot answer `Vacuous`
before it holds the token.
