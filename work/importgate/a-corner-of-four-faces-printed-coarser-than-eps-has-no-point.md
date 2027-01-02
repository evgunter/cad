---
id: a-corner-of-four-faces-printed-coarser-than-eps-has-no-point
kind: issue
title: A corner of four faces printed coarser than the run's ε refuses: its planes no longer share one point, and no healing moves them onto one
status: open
opened: 2027-01-02
priority: P2
cost: M
design: true
---


Found with
[`a-corner-three-of-whose-faces-share-a-line-is-sought-where-two-of-them-cross`](a-corner-three-of-whose-faces-share-a-line-is-sought-where-two-of-them-cross.md).

Ten bodies of two wedges stacked on one corner line and turned off the axes,
each printed to 8 digits (declaring 1e-6) and to 7 (declaring 1e-5). At the
run's ε, files that read:

| Print | 1.37e-12 | 1e-9 | 1e-8 | 1e-6 |
|---|---|---|---|---|
| full | 10 of 10 | 10 | 10 | 10 |
| 8 digits | 0 of 10 | 0 | 0 | 10 |
| 7 digits | 0 of 10 | 0 | 0 | 5 |
| 8 digits, PR 11743 | 0 of 10 | 0 | 2 | 10 |
| 7 digits, PR 11743 | 0 of 10 | 0 | 0 | 10 |

The rest refuse as an edge whose "description does not certify": the residual at
its end is of the order of the print's rounding, 1e-8 to 9e-8 m at 8 digits and
1e-6 to 3e-6 m at 7.

The corner is on four planes. Each is printed to within the file's ε_in, so the
file is sound, but they no longer share one point at ε. Wherever the vertex is
built, one of them misses it, and one of the edges that end there is between two
planes that do not meet there. Three planes always share a point, so a corner of
three does not do this.

PR 11562's review found the same of holes in cones printed to 8 digits
(`review/PR-11932/sound-cones.md` on `importgate/review-two-bands`, cause C),
which are 102 of the 144 refusals it counts there.

It is not what
`a-vertex-near-every-surface-refuses-past-the-files-band-from-their-corner` (on
PR 11743's branch) says: there the surfaces have a corner at ε, and the printed
vertex stands too far from it. Here they have none.

## The question

`[import]` heals a relation between surfaces that reads Zero at the file's band
"by one construction from a closed catalogue", and refuses one that "no
construction makes exact". That more than three surfaces share a point, or more
than two a line, is such a relation, and the catalogue has no construction for
it. Should it have one, which moves the planes by no more than O(ε_in) onto one
point and reports each move? If so, which plane moves where nothing in the
geometry prefers one, and what becomes of its other corners, which may each be
on four planes as well?
