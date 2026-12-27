---
id: a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations
kind: issue
title: A pair whose corner meets a point where the other's face touches itself refuses four of its six operations
status: dispatched
opened: 2026-12-27
priority: P1
cost: H
branch: boxfinish/a-substitution-names-a-face-it-meets
---

The pose is that of
[the substitution row that names a face not met](a-substitution-row-names-a-kept-face-the-dropped-one-does-not-meet.md):
one body `a` has a face whose own edge runs through one of its corners' points,
and the other, `b`, has a corner at that point.

**Measured** on main at 9a91e0df635, 45 drawn poses, all boxes and wedges on a
quarter grid:

| Operation | What it does |
|---|---|
| `a ∪ b` | builds the right body, and loses its names (the row above) |
| `a ∩ b`, `a − b`, `b ∪ a` | `Join(UnpairedLooseEnds { count: 2 })`, all 45 |
| `b ∩ a` | `ClassificationInvariant`, all 45: in 39, "the side of a fate edge the kept face holds lies in no piece of the dropped face" |
| `b − a` | builds in 38, empty in 7 |

In the family `chain`, 31 of the 206 operations with such a face in an operand
refuse (15 %), and 371 of the other 9,694 (4 %).

**Not traced.** That it is one cause is a guess: a site reads each corner of `a`
at the point by itself, where `a`'s material there is that of all of them.
