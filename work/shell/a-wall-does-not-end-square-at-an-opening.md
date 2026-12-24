---
id: a-wall-does-not-end-square-at-an-opening
kind: unit
title: A shell opened at a face that runs smoothly into its neighbours has no square end for its walls, so the top of a rounded box does not open
status: open
opened: 2026-12-23
priority: P0
cost: H
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth, opening-a-tangent-dome-ties-at-the-lift, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
---

## What is owed

The definition is in `crates/geom-brep/README.md` (O4, *Opened*): a shell
is the walls of the faces it keeps, and a wall ends square at its own
boundary, whether that leaves it inside the body or outside. The code never ends a wall square. It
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
- **Build the rim edge by edge round the opened region**, one end face for
  each edge. Nothing of an opened face is left, except where an end face
  happens to lie in it (at 90°).
- **Close the step where two walls that lean differently meet at the
  rim.** At a square corner between a wall that leans by 5° and one that
  is upright, at `t = 2`, the two ends reach the joint's inner edge 0.175
  apart. The joint is the surface through the old edge and its moved twin,
  and the higher wall shows a triangle of it.
- **A wall that sticks out can run into another part of the body.** The
  opened cavity is no longer inside the body by construction, so this
  needs a test, and refuses, typed.
- **Make the rim's record a list**: for each opened face, one end face for
  each edge it shares with a kept one, named by the two faces and that
  edge. `RimNaming` holds one annular face and one ring today, and
  `docs/GUIDE.md` says that each named face becomes a rim.
- **A leaning wall's rim changes from flat to square**, on a mouth that
  widens (a moulded cup with draft) and on one that narrows (a reducer's
  small end, a bottle, a top edge chamfered before hollowing).
  `docs/GUIDE.md` says so, and shows the plane cut that flattens one.
- `OpenFaceChartPartial` loses its reason: two faces on one surface meet
  smoothly, so the wall ends square at the edge between them.
- A square end along a straight or circular edge is a plane, a cylinder or
  a cone. Along any other edge it is a ruled surface that refuses, typed.
- Not looked at yet: openings on a void's face, and any scalar but `f64`.

The body itself is sound: on a 6 × 4 × 3 block with `R = 0.4`, `t = 0.2`,
subtracting the bore by hand gives one shell, valid at tier 3, with the
volume of its closed form.

## Where two ends meet at a corner

At a rim corner `V`, kept faces `A` and `B` share an edge `E` that ends
there. Their moved surfaces meet in `E'`. `A`'s square end cuts `E'` at `P`,
and `B`'s end cuts it at `Q`.

- **`P = Q`**: the two ends meet along one edge from `V` to that point. Where
  the ends lie on one surface they are one face, and that edge is not made.
  An opening beside smooth edges only is this case, since `A` and `B` have one
  normal at `V`.
- **`P ≠ Q`**: a face with corners `V`, `P`, `Q` closes the step, its side
  `PQ` on `E'`. It lies in the surface through `E` and `E'`. Between two
  planes that is a plane, and worked by hand a wall leaning by 5° beside an
  upright one at `t = 2` gives `PQ = 0.1750`, the number above.
- **A plane and a cylinder along the cylinder's axis direction** share a
  straight ruling, `E'` is parallel to it, and the surface is a plane again.
- **Where `E` is a circle** (a flat square to a cylinder's axis), the surface
  through `E` and `E'` is a cone or one of its limits, and `A`'s end cuts it
  in a conic, not a straight line. **Along any other edge** it is a general
  ruled surface.

So a step builds where the joint is a plane and both ends are planes, and
every other step refuses, typed. A corner where three or more kept faces meet
builds where all their ends reach one point, and otherwise refuses: a face
that has only the corner on the rim has no edge there to end along.

**Whether two ends lie on one surface is decided once, before any face
moves**, by the predicate that the merge at rest uses. Ends decided one
surface get one stored surface, so no nearly equal pair is minted, and an
answer in the band refuses. The opened face's surface is not compared,
because it is not read.

## How the ends are built

- **The offset doors need no change.** In the copy that becomes the cavity,
  the opened region is replaced by real faces: on each rim edge its square end,
  held still, and one far cap to close them. The kept faces then move together
  through the door they use today. Tried on the box of 60 × 40 × 30 with all
  twelve edges rounded at 4, opened at `t = 2`: the general door moves it, the
  result validates at tier 2, and the rim corner lands at (4, 4, 28).
- **The rim is one ring, then cut.** The copy's moved rim becomes a ring of
  the opened region's face, and struts from old corners to moved ones cut that
  annulus, one only where two neighbouring ends lie on different surfaces.
- **A step's joint plane is held still too**, since it holds both `E` and
  `E'`. The two ends share one corner before the move and have two after it,
  and an edge of no length cannot be moved. So the copy starts one end parallel
  to its place, a little along `E`, with the joint between the two, and the
  move carries that end back. This has not been tried.
