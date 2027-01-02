---
id: a-floor-beside-an-overlap-is-named-apart-by-a-tool-assembled-and-one-united-first
kind: issue
title: A floor beside the overlap of a cut's tool parts cites one wall more when the parts are assembled than when they are united first
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What a user meets

What is cut is two wedges that touch along the line `y` = `z` = 0, `x` in 0..1: one of
section (`y`, `z`) = (-0.5, 0.4), (-0.5, 0), (0, 0), and one of section (0, 0), (0.5, 0),
(0.5, 0.4). The tool is a slab whose top is `z` = 0, `y` in -1..1, and a wall that stands
on the slab, `x` in 0.25..0.75, `y` in -1..0, `z` in 0..0.4.

The result has one floor under the second wedge, `y` in 0..0.5. The cut by the parts
assembled tells it by the wedge's four walls, the slanted one among them. The cut by the
`Union` of the parts tells it by three, without the slanted one. So a selection of the
floor does not carry over from the one way to the other. In one way alone the two orders
of the parts agree, and each name is on one face.

Found in three random cuts, with no name on a wrong face.

## Why

Each name is right by the rule as it stands (`crates/editor-core/src/names/README.md`,
"Faces"): a wall is cited where it divides the piece from an obstacle, a part of the
*parent* that no piece holds. Along the line `y` = 0, between `x` = 0.25 and 0.75, what
lies beyond the floor is the foot of the wall.

- Assembled, the parent is the slab's own top. The foot is a part of it that the uniting
  took, so it is an obstacle, and the slanted wall stands between.
- United first, the parent is the top of the united tool, which ends at the foot. Nothing
  of the parent lies beyond, so nothing there divides.

A cure therefore decides what the parent of a piece is when an earlier operation has cut
it back. That is the question that
`work/borders/a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part.md`
puts to N2, and it is to be decided there and not for this case alone.

## Done when

That question is answered, and a test holds the two ways of this cut to the answer.
