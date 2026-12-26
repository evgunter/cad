---
id: a-wall-does-not-end-square-at-an-opening
kind: unit
title: An opened shell has only flat rims, so the flat top of a block with rounded edges refuses at every thickness
status: dispatched
opened: 2026-12-23
priority: P0
cost: H
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth, opening-a-tangent-dome-ties-at-the-lift, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
branch: shell/tangent-rim
---

## What is owed

The definition is in `crates/geom-brep/README.md` (O4, *Opened*): the author
says how a wall ends beside an opened face, flat, square or mitred. The code
has no such choice, and makes every rim flat. This row owes the choice and
the square end. The mitred one is `a-shell-has-no-mitred-rim`.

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
- the Klein bottle's bulb does not open at its tube's end, a flat disc in
  a bore: the wall stands outside the disc, and the shell refuses
  `NotValid` with `RingOutsideOuter`. `the_solid_bulb_does_not_shell`
  (`demos/tour/tests/klein.rs`) pins it.

## What the build has to do

- **One routine makes the walls of a set of faces**, with the mode as its
  argument, and shell is its caller.
- **The mode is one per shell.** The document stores it with the opened
  faces, so that a closed shell has none. The kernel's door and Python's
  take it as a required argument. The GUI starts at square and writes what
  the person leaves there. A document without one refuses to load, and the
  checked-in ones are written again as flat, which is what they are.
- **Flat stays as main has it**, and its refusals name square: where the two
  faces run smoothly together, and where the wall does not reach the opened
  face.
- **An unbuilt mode refuses by name**, until the mitred one is built.
- **For the square end, read at each edge between a kept face and an opened
  one which comes first**: the opened face where the angle inside the body
  is under 90°, and the strip of the kept face's normals where it is more.
  At 90° they are one surface, so a reading that cannot tell takes either.
- **The strip is** a plane along a straight edge, and a plane, a cylinder
  or a cone along a circular one.
- **At a convex corner of the opening, keep both walls whole.** Where one
  end stands lower than its neighbour, the neighbour's inner side runs on
  up to its own end. Two narrowing walls that lean equally meet in one line,
  with no step. At a re-entrant corner the ends run on until they meet.
- **Make the rim's record a list**: for each opened face, one end face for
  each edge that it shares with a kept one, named by the two faces and that
  edge.
- **Refuse, typed**: a strip along an edge that is neither straight nor a
  circle; one beside a round whose radius is no more than `t`; and two
  curved walls that lean differently at one corner.
- `OpenFaceChartPartial` loses its reason: two faces on one surface meet
  smoothly, so the strip stands at the edge between them.
- **Count again** the random openings of the log (2026-12-26): main opens
  1622 of 1902, a wall narrows in 863 of those, and the count says how many
  of them this end still opens.

The body itself is sound: on a 6 × 4 × 3 block with `R = 0.4`, `t = 0.2`,
subtracting the bore by hand gives one shell, valid at tier 3, with the
volume of its closed form.
