---
id: a-wrapped-loft-needs-walls-whose-rim-is-one-point
kind: issue
title: the match that joins points facing the same way (wrap) needs loft walls whose rim on one section is a single point, which the loft refuses today
status: dispatched
opened: 2026-12-22
priority: P1
cost: H
branch: loftmatch/wrap
---


`wrap` (`crates/sweep/README.md`, a loft's correspondence) joins two
points where one plane touches both sections with both on one side. Its
walls are of four kinds:

- a side against a parallel side: a flat quad, as today;
- a side against a point: a flat triangle;
- a corner against an arc: a piece of an oblique cone, its apex at the
  corner;
- an arc against an arc over the same range of directions: a developable
  patch.

The second and third have a rim that is one point. Both build
(`crates/sweep/README.md`, "A wall that comes to a corner"), from the
match `struts` with two ends at one point.

`wrap` is built for convex outlines in parallel planes
(`crates/sweep/README.md`, "What `wrap` decides"). The Loft tool's
match row offers it, and fills it in where it builds and "In order" does
not (`crates/viewer/README.md`, "A loft says how its sections match").

## Owed

- Sections in planes that are not parallel refuse (`NotParallel`). The
  rule's statement already covers them.
- The struts of a wrapped loft that matches and is refused for its body (its
  sections in one plane, say) are in no picture: `Lofted::struts` goes with
  the body that was not built, so the tool has nothing to draw. The struts of
  "In order" are drawn there.

## What the walls refuse with three or more sections

- **At v-degree 2 or more, any wall with a corner for a rim**
  (`SkinError::CornerRimDegree`). The wall meant is known
  (`crates/sweep/README.md`, "What a loft's wall is"): a corner is one
  point at every `u`. The kernel still interpolates weighted control
  points, and a corner has no weights of its own, so this waits on
  `work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`.
  Between polygons no weight enters, so those could build before it.
- **At v-degree 1, two listed struts that are one edge across a slab and
  end part way along a side of it** (`SkinError::StrutsShareASlab`). The
  edge would need one name for two struts. Where both ends are vertices it
  is built, and `wrap` always names it.

## Holes

Two holes that change places refuse at v-degree 1 (`HolesCross`). A hole
cannot leave the outer loop there: each slice is the blend
`(1 - t)·A + t·B`, and a blend of outlines that hold two others holds
theirs. At v-degree 2 or more neither is checked, and under `in_order` and
`struts` never
(`work/lathe/self-overlapping-spines-build-and-validate.md`).

The designers' worked numbers are on PR 9154. For a 20 × 10 rectangle to
a centred circle: 4 triangles and 4 cone pieces, the struts at 0°, 90°,
180° and 270° on the circle. That body is
`sweep::test_support::rectangle_to_circle`: it stands at rest, holds the
hull's volume, meshes watertight, and comes back from STEP.
