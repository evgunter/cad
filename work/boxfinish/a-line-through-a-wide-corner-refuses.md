---
id: a-line-through-a-wide-corner-refuses
kind: issue
title: A line through a wide corner of a loop refuses at every corner, though it meets it once
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [a-crossing-at-a-splines-crease-refuses-on-its-spread, an-endless-splines-seam-that-is-a-corner-is-no-legs-end]
---

Found by the review of PR 11931 (its M3).

## What is so

A closed square as a clamped spline of degree 1 to 3, read with no ends, and a line through one corner at 0.2 to 2.5 rad to
the first side, crossing into the square: one meeting. `meet` refuses all 36 readings (six angles, three degrees, both
orders) wherever the seam is. Before PR 11931 the 36 with the seam at that corner were answered, since the walk ran on past
the seam along no side of the square, and those with the seam at the next corner refused.

**No finished body reaches it**: tier 3 refuses an edge whose carrier has a crease inside. A seam that is a corner is no
crease to that check, and no body with one is known.

## The cure to try

ONECOPY's row has it: where every direction of the one curve about the pair stands at a proved angle to every direction of
the other, two pairs within `G` of touching lie within `2G/sin ψ` of each other. At a right corner the tangent jumps by
`√2`, more than any sine, so the bound by the jump cannot.

**Closes when** the 36 are one meeting each, wherever the seam is.
