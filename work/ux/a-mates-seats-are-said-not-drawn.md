---
id: a-mates-seats-are-said-not-drawn
kind: issue
title: a mate's seats are said as kernel addresses ('the start rim edge over piece 1 of loop 0 step 0 of Extrude 1'), not lit on the bodies in pairs
status: closed
opened: 2026-12-18
priority: P1
cost: M
refs: [committed-nodes-do-not-light-the-faces-they-reference, edge-picking-is-unforgiving]
branch: ux/mate-marks
pr: 9789
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). The mate row said: "on axis: the start rim edge over piece 1 of loop
0 step 0 of Extrude 1, on tube1; on point: the start cap vertex over the
start of piece 0 of loop 0 step 0 of Extrude 1, on tube1; to axis: the
end meridian edge over piece 0 of the outer circle of HollowTube 1, on
elbow; to point: the end meridian vertex over the start of piece 0 of
the outer circle of HollowTube 1, on elbow". Ev: "pretty inscrutable",
and the idea: "when you have a mate row selected, it highlights the
things you've chosen on each piece, with the things that are supposed
to correspond highlighted in pairs in the same color? so the two rims
get one color and the two vertices get another".

The seats are drawn by `mate_picks_row` (`pane/create.rs`) as words
only; the viewport marks the selection and the held picks
(`marks::Held`, fixed slots) but not a mate row's seats as pairs.

## Fix

With a mate row focused (see `clicking-in-a-mate-row-does-not-focus-it`),
light each seat's entity on its body, the `on` and `to` of one seat
role in one colour (axis with axis, point with point, face with face),
a different colour per role, and the rows' words shortened to the role
and a swatch of that colour. The kernel address can stay in the hover.
The committed-node half (selecting a committed Mate lights nothing) is
`committed-nodes-do-not-light-the-faces-they-reference`; one mark
should serve both.
