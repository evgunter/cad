---
id: a-wall-does-not-end-square-at-an-opening
kind: unit
title: A shell opened at a face that runs smoothly into its neighbours has no square end for its walls, so the top of a rounded box does not open
status: dispatched
opened: 2026-12-23
priority: P0
cost: H
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth, opening-a-tangent-dome-ties-at-the-lift, shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue]
branch: shell/tangent-rim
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
- **Build the rim edge by edge round the opened region**: an end for each
  edge, and one face for the ends that lie on one surface and share an edge. Nothing of an opened face is left, except where an end face
  happens to lie in it (at 90°).
- **Close the step where two walls that lean differently meet at the
  rim.** At a square corner between a wall that leans by 5° and one that
  is upright, at `t = 2`, the two ends reach the joint's inner edge 0.175
  apart. The joint is the surface through the old edge and its moved twin,
  and the higher wall shows a triangle of it.
- **A wall that sticks out can run into another part of the body.** The
  opened cavity is no longer inside the body by construction, so this
  needs a test, and refuses, typed.
- **Make the rim's record a list** of the end faces, each with the edges of
  the opening that it ends. `RimNaming` holds one annular face and one ring today, and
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

So a step builds where the joint is a plane and each end is a plane or the
patch on a cylinder's conic, and every other step refuses, typed. A corner where three or more kept faces meet
builds where all their ends reach one point, and otherwise refuses: a face
that has only the corner on the rim has no edge there to end along.

**Whether two ends lie on one surface is decided once, before any face
moves**, by the predicate that the merge at rest uses. Ends decided one
surface get one stored surface, so no nearly equal pair is minted, and an
answer in the band refuses. The opened face's surface is not compared,
because it is not read.

## How the ends are built

- **The inner rim is known before anything is solved.** Along a rim edge it is
  the edge carried by `t` along its own face's normal. No reading of the opened
  face enters it.
- **The closed cavity is built as it is today, and its rim is then cut.** At
  each rim corner the kept walls' moved edge `E'` is ended where the carried
  rim edge of either wall crosses it, longer or shorter than the closed
  cavity's. The cavity's face behind the opening is left as the bare region
  inside that rim, whatever surface it had, and glues to the opened face as a
  ring. Struts from old corners to moved ones cut the ring into the end faces.
- **No offset door changes, and no held copy is needed.** Every door that
  builds a closed cavity serves. The general door alone does not: over the
  openings that the suites build it loses ten (coaxial cones, a torus elbow,
  walls drawn from sketch arcs), which the axial door builds.
- **An opened face goes into the closed cavity as far as the finished cavity
  does there**: to the nearest of the walls' ends, and not at all where they
  end in it or past it. The gates read that cavity, so what they need is what
  the finished body has. On a round's conic the wall leans most between the
  edge's ends, so that place is read too.
- **What still reads the opened face** is that closed cavity. It decides no
  point of the result, but it can refuse
  (`an-opening-beside-a-round-no-wider-than-the-wall-refuses`).

## What opened before

Every rim edge of every opening that the suites build is a line or a circle
(sweep, topo, editor-core and verbs; `f64` and `Interval`). Nearly all are square already: the opened face holds the wall's
normal, so its end lies in that face and nothing changes. The others are
circles of one lean, on spheres, cones, cylinders and a torus.

The suites did not open a leaning flat wall or a slanted mouth. Measured at
`7bce3cf27`, before the ends were square, 60 mm parts, `t` = 0.5 and 2 mm, all valid at tier 3:

- a cup drafted by 2, 5 and 15 degrees, widening and narrowing, with sharp
  corners, with 4 mm rounded corners, and with a rounded floor too: 36 of 36
  open. A rounded corner's mouth edge is an ellipse on a tilted cylinder;
- a cylinder and a cone, widening and narrowing, cut at 0, 1, 10 and 30
  degrees: 24 of 24;
- a dome cut at 20 degrees, a wedge of a ball's zone and a half-cylinder bar
  cut at 20 degrees open. A wedge of a cone refuses ("its kind of curve has no
  exact offset here").

## The end along a conic

On a cylinder of axis `w` and radius `r`, a plane cuts `c0 + r n + h(n) w` with
`h` affine in the outward normal `n`. A point of the end is that less `s n`, so
with `n` on the unit arc's rational quadratic the end is one rational patch,
quadratic along the edge and linear across it. Its inner edge is an ellipse.

On a cone the cut stands at `v = k / (a + b n)` along its generator, so the end
is one rational patch too, of degree four along the edge. Its inner edge is a
rational quartic and lies in no plane.

An arc past a third of a turn is several such pieces, joined smoothly at one
degree more. One piece for a whole turn has degree 5 on a cylinder and 10 on a
cone. The first costs four times as much, and the certificate of an edge on the
second would pass the degree that its bounds can form.
 A plane cuts a sphere in a circle, whose
end is a cone, a cylinder or a plane. A torus or a spline cut by a plane is
none of these, and refuses.

## The steps that are not flat

`VP` and `VQ` are where the joint cuts each end, and `VQ` is the wall's normal
at `V` only where the two walls run smoothly into each other. Two shapes that
opened before the ends were square have a step outside two flat ends on a flat
joint:

- **a half-cylinder bar with a slanted mouth**: the joint is flat and one end
  is the conic patch, cut by it along a rational quartic. It builds;
- **a wedge of a ball's zone**: `E` and `E'` are circles on one axis, so the
  joint is a cone, and the flat end cuts it along a hyperbola. It refuses
  (`a-wedge-of-a-cone-or-of-a-balls-zone-does-not-open-at-its-flat-top`).
