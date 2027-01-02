---
id: a-plane-through-a-pole-certifies-no-meridian-off-the-walls-boundary-column
kind: issue
title: Half an egg whose meridians are its wall's section with a plane, on interior columns, refuses DescriptionUncertified at the pole
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-plane-through-a-spline-walls-pole-refuses-to-split, a-turn-at-a-nets-pole-is-read-where-the-images-end-and-a-fit-does-not-pin-that]
---

Measured by the review of PR 11668. Take half an egg, its side one closed spline
wall with a pole at each end, its two meridian edges each stated as the
intersection of the wall and the plane through the axis. Where a meridian is an
interior column of the net, the edge refuses at the pole:

`DescriptionUncertified { PlaneNurbs(FootPointInconclusive) }`

Only a meridian on the net's boundary column is accepted. So a cut of the egg
through its poles could not state its section edges, and the joint at the pole
is never asked.

The same reading stops a sound body that no plane cuts: a wedge of an egg whose
wall is two lunes does not rest, `MergeUndecidedAtRest` from
`FootPointInconclusive` at the pole (measured by the same review).

SPLICE's `a-plane-through-a-spline-walls-pole-refuses-to-split` stops the same
cut earlier, at the corner's normal, and is another reading: this one is behind
it. Likely, and not traced: the foot on the wall is searched for where the
wall's derivative along the collapsed side is zero, so the search does not
settle.

**Rows:** half an egg with both edges so stated, on interior columns and on the
seam, at rest with half the closed form.

P1: `the-egg-and-the-elliptic-prism-meet-the-bar` cuts an egg through its poles.
