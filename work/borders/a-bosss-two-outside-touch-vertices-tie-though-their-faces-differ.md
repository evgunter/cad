---
id: a-bosss-two-outside-touch-vertices-tie-though-their-faces-differ
kind: issue
title: The two vertices where a split's plane touches a boss's foot from outside tie, though one is the plate's and one the boss's
status: open
opened: 2026-12-25
priority: P3
cost: M
---

## What

A boss on a plate, split by a plane that touches the boss's foot at one point
and leans over the boss. The half above is pinched at the touch and holds two
vertices there. Neither holds any of the foot's rim, so both say `Outside`
(`names/README.md`, Vertices), and they tie: a selection of either is
ambiguous. Pinned by
`a_split_that_touches_a_rim_is_named::a_touch_at_a_bosss_foot_is_outside_the_pinched_half`.

## What tells them apart

The faces round them, read off the pose and not measured: one vertex is a
corner of the plate's material, and so lies on the plate's top, and the other
is a corner of the boss's, and so lies on the boss's wall. The rim is where
those two faces meet. The sense reads the rim alone. A corner of the operand
that a split holds as several vertices is told apart by `Keeps`, which cites
edges; here no edge of the operand runs from either vertex.

## Done

When the two have names that differ and say which part each is a corner of, or
the page says why they tie. New words in a name are the design page's to decide.
