---
id: a-wall-does-not-end-square-at-an-opening
kind: unit
title: A shell opened at a face that runs smoothly into its neighbours has no square end for its walls, so the top of a rounded box does not open
status: open
opened: 2026-12-23
priority: P0
cost: H
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth, opening-a-tangent-dome-ties-at-the-lift, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
design: true
---

## What is owed

The definition is in `crates/geom-brep/README.md` (O4, *Opened*): a shell
is the part of the body in the walls of the faces it keeps, and a wall
ends square at its own boundary. The code never ends a wall square. It
makes the closed shell, moves the cavity's side of each opened face back
out to that face, and glues the pair as a whole ring, so every rim lies in
the opened face.

Measured at `f64` on main, 2026-12-23:

- a block with all twelve edges rounded refuses to open at its flat top,
  at any thickness: the moved rounds top out a wall's thickness below it;
- beside a round of radius `R` meeting the opened flat at a crease of
  angle `a`, the moved round reaches the flat only where
  `R·cos a ≤ R − t`, so ordinary creases refuse as well (a bar of radius 1,
  `t = 0.2`: 20° refuses and 45° builds);
- beside a flat neighbour at `t = 0.2`, a crease of 10° leaves a rim 1.15
  wide, one of 5° leaves 2.29, and one of 2° refuses
  `DescriptionUncertified`;
- a cylinder under a cap that is 0.0001° off tangent opens with a curved
  lip 0.218 high, at `r = 0.5`, `t = 0.05`.

## What the build has to do

- **One routine thickens a set of faces of a body** by `t`, inward, and
  shell is its caller. It has no notion of an opened face, only of edges
  that one face of the set has and edges that two have. An opened face
  then needs no offset of its own, so opening a round whose radius is at
  most `t` is no longer refused for that.
- **The body trims the square ends that would stand out of it** (the
  edges under 90°). There the rim is what the code builds today.
- **Build the rim edge by edge round the opened region.** Whole-ring
  gluing is the case where every edge leaves a strip.
- **Make the rim's record a list**: for each opened face, the strips of it
  that are left (none, one or several), and one end face for each
  square-ended edge, named by the opened face and that edge.
  `RimNaming` holds one annular face and one ring today, and
  `docs/GUIDE.md` says that each named face becomes a rim.
- **Say which end an edge has by its angle against 90°**, all along it. In
  the band of 90° the two ends are the same rim to within the tolerance.
  An edge that passes through 90° refuses, typed.
- **Mouths that narrow change from a flat rim to a square one** (a
  reducer's small end, a bottle, a top edge chamfered before hollowing),
  so `docs/GUIDE.md` says so, and shows the plane cut that flattens one.
- `OpenFaceChartPartial` loses its reason: two faces on one surface meet
  smoothly, so the wall ends square at the edge between them.
- A square end along a straight or circular edge is a plane, a cylinder or
  a cone. Along any other edge it is a ruled surface that refuses, typed.
- Not looked at yet: openings on a void's face, and any scalar but `f64`.

The body itself is sound: on a 6 × 4 × 3 block with `R = 0.4`, `t = 0.2`,
subtracting the bore by hand gives one shell, valid at tier 3, with the
volume of its closed form.
