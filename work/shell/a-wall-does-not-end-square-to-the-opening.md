---
id: a-wall-does-not-end-square-to-the-opening
kind: unit
title: An opened shell cannot end its walls square to the opening, so a cup with a small round on its rim has no flat rim
status: parked
blocked_on: [a-wall-does-not-end-square-at-an-opening]
opened: 2026-12-30
priority: P1
cost: H
refs: [a-face-that-the-wall-uses-up-refuses-the-whole-shell, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
---

## What is owed

The mode *square to the opening* of O4, *Opened*
(`crates/geom-brep/README.md`), ruled by Ev in PR 12367: every rim lies in the
opened face, and a wall that leans in over the opening turns straight out `t`
below it. It serves the small edge breaks that the end square to the wall has no
answer for.

It is built on the walls, the corners and the rim records of the end square to
the wall, so it waits for them.

## What the build has to do

- **The mode is `OpeningMode::SquareToOpening`**, in the document, Python and the
  guide.
- **The GUI starts at it** once this is built. Till then it starts at flat.
- **At each wall that reaches the opened face, read which of two ends leaves
  the narrower rim**: flat's, or the side that goes straight out
  from where the moved face lies `t` below the opened one. At an upright wall
  they are one surface, so a reading that cannot tell takes either.
- **The straight side is** what the opened face's normals sweep along the
  hollow's edge. Over a flat opened face that is a plane, a cylinder, an
  elliptic cylinder or a spline swept straight. Over a cylinder, a sphere or a
  cone it is a plane or a cone along an edge that runs along the face or turns
  with it.
- **Each wall by itself**, and not the hollow as a set: a kept strip of the
  opened plane keeps its wall, a corner of one wall in and one out has no jog,
  and in a tray no deeper than `2t` a side stops at the floor's wall.
- **At a re-entrant corner the ends run on until they meet.** At a convex one
  every rim lies in the opened face, so there is no step.
- **Make the rim's record a list**: for each opened face, the rim and the
  straight side of each wall that reaches it, named by the two faces, and by
  the edge that they share where they share one.
- **Refuse, typed, at first**: an edge of a curved opened face that gives no
  such surface; an edge along which the wall changes from leaning in to leaning
  out (a tube cut on a slant), whose straight side is a crescent; a wall beside
  two opened faces that share an edge; and a face that the wall uses up
  (`a-face-that-the-wall-uses-up-refuses-the-whole-shell`), save a chamfer at
  the mouth.
- **A volume alone cannot tell the two square ends apart**: along one straight
  edge they are mirror images. A row checks that the rim lies in the opened face.
- **Count again** the random openings of the log (2026-12-26): main opens
  1622 of 1902, a wall narrows in 863 of those, and the count says how many
  of them this end still opens.
