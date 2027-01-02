---
id: a-departure-past-a-window-that-holds-two-roots-skips-the-lobe-between-them
kind: issue
title: An edge's departure past a touch window that holds two roots answers the side after them, though the lobe between is up to 90 epsilon deep
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the review of PR 11599.

## What

`geom_brep::curve_face::carrier_distance::departed` steps over a touch or
tangency window at the edge's end, and reads the side past it. The window
may hold one touch, or a pair of roots that the method could not tell apart.
Where it holds a pair, the edge leaves to one side between them, and the
answer is the side after the second.

The lobe between them can be well past the tolerance. Over 30,000 random
edges each, the review found about 112 on a cone and about 68 on a cylinder
whose lobe went the other way than the answer, by up to about 90 ε. On a
cylinder it is main's behaviour from before that PR.

The code's comment says that the side past the window is the same whichever
of the two it holds. That is true of the side past it, and says nothing of the
lobe.

No Boolean is known to build a wrong body from it.

## Done when

It is decided how deep a lobe an edge may skip and still leave to the side after
it, and the departure holds to that or refuses; with a row for a pair of
roots whose lobe goes the other way.
