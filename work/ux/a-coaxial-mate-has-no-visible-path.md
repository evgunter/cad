---
id: a-coaxial-mate-has-no-visible-path
kind: issue
title: nothing shows how to make a coaxial mate: which kind, and which pick reads which axis (an elbow's curved wall reads the torus's axis, not the tube's)
status: closed
opened: 2026-12-18
priority: P1
cost: M
branch: ux/mate-marks-2
pr: 9810
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). Ev: "how can i do a coaxial mate? like, connecting a hollow elbow
tube to a hollow normal tube". Nothing in the placement editor says
which kind makes two tubes share an axis, or what a pick gives a seat.
For the elbow, its curved wall reads the torus's centre axis, not the
tube's own axis there, so the axis must come from an edge (the end rim
or a meridian edge); a face pick on the wall silently gives the wrong
axis.

## Fix

Show what a pick gives before and after it is taken: while a row is
focused, hovering a candidate draws the axis, plane or point it would
seat (a line along the axis, a disc for the plane, a dot for the point),
and a seated row keeps drawing them (pairs coloured as in
`a-mates-seats-are-said-not-drawn`). The kind buttons say in their
hover what each joint does ("same axis", "faces flush", "axis and a
point: butted end to end"), better as a small picture than words.
design: which axis a face of a torus offers (its own centre axis, or
the tube's axis at the picked point) is a choice, and so is whether the
editor offers kinds by what was picked.

## Closed

PR 9810. Hovering something under a mate row draws what a click on it would
give the mate (a line along the axis, a circle on the plane, a dot at the
point), seen through the solid and before the click; a seated row and the row
that just landed keep drawing it. With no row yet, the first pick says the
kind. Each kind's button says in words what its joint does.

The two choices this row left open: a torus face still offers the torus's
centre axis, which is now seen to stand clear of the tube before anyone picks
it; and a new row takes the kind the person last chose where that kind reads
the pick, otherwise the pick's own.

Not built: a picture on the kind buttons in place of the words. The pattern
tool's direction pick has the same gap, filed as
`a-patterns-direction-pick-does-not-show-its-direction`.
