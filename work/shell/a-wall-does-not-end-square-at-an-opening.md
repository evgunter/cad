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
says how a wall ends beside an opened face, flat, square to the opening, square
to the wall or mitred. The code makes every rim flat. This row owes the end
**square to the wall**. The end square to the opening is
`a-wall-does-not-end-square-to-the-opening`, and the mitred end is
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
- **Name the mode for what it is square to**: `OpeningMode::SquareToWall`, and
  the same in Python and the guide.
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
- **Refuse, typed, for good**: a wall that reaches the opened face behind a kept
  one narrower than itself (a round of radius under `t`, a 45° chamfer of leg
  under `t`). The refusal names square to the opening once that is built, and
  till then says to break the edge after shelling.
- **Refuse, typed, at first**: a strip along an edge that is neither straight nor
  a circle, and two curved walls that lean differently at one corner.
- `OpenFaceChartPartial` loses its reason: two faces on one surface meet
  smoothly, so the strip stands at the edge between them.
- **Count again** the random openings of the log (2026-12-26): main opens
  1622 of 1902, a wall narrows in 863 of those, and the count says how many
  of them this end still opens.

The body itself is sound: on a 6 × 4 × 3 block with `R = 0.4`, `t = 0.2`,
subtracting the bore by hand gives one shell, valid at tier 3, with the
volume of its closed form.

## What the build found

PR 10930. The rules are in `crates/geom-brep/README.md` (O4, *Opened*), and the
code is `crates/topo/src/shell/square.rs`.

- **The hollow is moved in with the opened faces where they stand, and its
  mouth is then cut.** Where a wall runs smoothly into the opened face there is
  no such hollow, and the opened faces go in first, as far as the deepest end.
  Both ways give one body wherever both build.
- **An opened body with uneven walls does not shell again**, since four planes
  meet at a corner of its mouth
  (`an-opened-cup-with-uneven-walls-does-not-shell-again`).
- **A kept face counts as narrower than the wall where a round in its place
  would have a radius under `t`**, read from the opened face and from the wall
  behind it: a round of radius `r` begins `r·(1 − cos φ)` inside the other face,
  with `φ` the turn between the two. A round is so for a radius under `t`, and a
  45° chamfer for a leg under `t`. A face long one way is a side that leans, and
  one that turns little, as on a body of twenty sides, is as wide as the round
  it stands for: each has an end of its own.
- **An end can still cut into the wall behind it**, between a slight turn and a
  sharp one, and that refuses by itself (`Thinned`).
- What the end square to the wall does not build has a row each:
  `a-square-end-along-an-elliptic-edge-is-not-built`,
  `a-shallow-tray-with-a-round-edge-does-not-open-square`,
  `a-short-side-of-a-mouth-between-two-square-ends-refuses`,
  `an-overhang-far-from-a-round-edge-refuses-a-square-opening` and
  `a-square-end-refuses-where-a-seam-slides-past-a-corner`. Three walls or more
  that end at different heights at one corner refuse as well.
- A name says what an end stands at. A corner whose ends become level loses
  the names of its step, and no name passes to another thing.
