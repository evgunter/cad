---
id: an-edge-beside-a-face-with-a-horn-is-classed-by-its-whole-corners
kind: issue
title: Beside a face that touches itself with a horn, an edge can be classed outside a solid that it goes into, and the other way round
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Found by the review of PR 11904. Main had it before that PR, and the PR cures it
for every other face.

A face that touches itself at a point holds a *horn* there where two of its
edges leave along one ray and bend apart (`crates/topo/src/link/README.md`).
`Pinches::held` (`crates/topo/src/boolean/pinch.rs`) hands the corners of such a
face to the cone that classes an edge as they are, whole, and not cut where the
face ends. So the cone holds the face over directions that it does not have, and
an edge there is read `On`, or `Out` where it goes into the solid, or `In` where
it leaves it. **It is not only the edges along the horn's ray**: a name asks
whether the class is `Out`, so a name can be wrong too. That was not run.

## Measured

A small drawn prism on a lattice, set at the touching point of the drawn solids
`horn` and `along` (branch `probe/self-touching-faces`), each class against the
solid just along the edge:

| Family | Documents | With a wrong class there | Operations of the right volume with `In` and `Out` confused |
|---|---|---|---|
| `horn` with a drawn prism | 54 | 27 | 80 |
| `along` with a drawn prism | 53 | 21 | 50 |

`along` is not all horns, and was not split by face. With prisms that stand
upright, as those families draw them, only `On` was read for a wrong class.

## What a cure takes

Cutting these corners too is not enough. Over 125 of the first family's
documents it takes the wrong classes from 438 to 265, and the operations that
are right from 239 to 235. The whole corners are needed for an edge along the
horn's ray, which first order does not place: it stands inside the horn, or on
either side of it, by its bend. `link::tied` orders two edges on one ray so, and
`Pinches::runs_inside` reads a kept edge by it already.

**Done when** the count of wrong classes over those two families is none, and no
right operation is lost.
