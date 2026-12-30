---
id: a-wall-does-not-end-square-at-an-opening
kind: unit
title: An opened shell has only flat rims, so the flat top of a block with rounded edges refuses at every thickness
status: dispatched
blocked_on: [a-shell-does-not-say-how-its-walls-end]
opened: 2026-12-23
priority: P0
cost: H
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth, opening-a-tangent-dome-ties-at-the-lift, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
branch: shell/tangent-rim
pr: 10930
---

## What is owed

The definition is in `crates/geom-brep/README.md` (O4, *Opened*): the author
says how a wall ends beside an opened face, flat, square or mitred. The code
has no such choice, and makes every rim flat. This row owes the square end.
The choice is `a-shell-does-not-say-how-its-walls-end`, and the mitred end is
`a-shell-has-no-mitred-rim`.

Measured at `f64` on main, 2026-12-23:

- a block with all twelve edges rounded refuses to open at its flat top,
  at any thickness: the moved rounds top out a wall's thickness below it;
- a box with its upright edges rounded refuses to open at a side;
- beside a round of radius `R` that meets the opened flat at a crease of
  angle `a`, the moved round reaches the flat only where
  `R·cos a ≤ R − t`, and refuses elsewhere (a bar of radius 1, `t = 0.2`:
  20° refuses and 45° builds);
- beside a flat neighbour at `t = 0.2`, a crease of 10° leaves a rim 1.15
  wide, one of 5° leaves 2.29, and one of 2° refuses
  `DescriptionUncertified`;
- a cylinder under a cap that is 0.0001° off tangent opens with a curved
  lip 0.218 high, at `r = 0.5`, `t = 0.05`;

## What the build has to do

- **One routine makes the walls of a set of faces**, with the mode as its
  argument, and shell is its caller.
- **The GUI starts at square** once this is built.
- **For the square end, read for each wall that reaches the opened face which
  leaves the narrower rim**: flat's end, or the side that goes straight out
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
- **A volume alone cannot tell the two meanings of square apart**: along one
  straight edge they are mirror images. A row checks that the rim lies in the
  opened face.
- **Count again** the random openings of the log (2026-12-26): main opens
  1622 of 1902, a wall narrows in 863 of those, and the count says how many
  of them this end still opens.

The body itself is sound: on a 6 × 4 × 3 block with `R = 0.4`, `t = 0.2`,
subtracting the bore by hand gives one shell, valid at tier 3, with the
volume of its closed form.
