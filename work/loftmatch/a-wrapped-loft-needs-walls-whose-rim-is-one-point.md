---
id: a-wrapped-loft-needs-walls-whose-rim-is-one-point
kind: issue
title: the match that joins points facing the same way (wrap) needs loft walls whose rim on one section is a single point, which the loft refuses today
status: dispatched
opened: 2026-12-22
priority: P1
cost: H
branch: loftmatch/point-rim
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

## Owed

- `wrap` itself: each loop cut at the direction of every section's sides.
  Whether two sides are parallel is decided under the band, and
  undecided refuses. An outline that is not convex refuses, naming the
  section and offering `in_order` or `struts`.
- Sections in planes that are not parallel refuse at first. The rule's
  statement already covers them.
- The Loft tool's match row owes the choice: "Wrap", between "In order"
  and "Match points", with "join the sides that face the same way" beside
  it, and filled in where it builds and "In order" does not. It is a
  variant of `MatchChoice` and a second trial in `MatchDraft::stands`
  (`crates/viewer/src/loftmatch.rs`).

## What the walls refuse with three or more sections

- **At v-degree 2 or more, any wall with a corner for a rim**
  (`SkinError::CornerRimDegree`). The wall meant is known
  (`crates/sweep/README.md`, "What a loft's wall is"): a corner is one
  point at every `u`. The kernel still interpolates weighted control
  points, and a corner has no weights of its own, so this waits on
  `work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`.
  Between polygons no weight enters, so those could build before it.
- **At v-degree 1, two struts that join the same two points across one
  slab and part in another** (`SkinError::StrutsShareASlab`). It can be
  told what is right: one edge there, and no wall. It is not built,
  because that edge would be both struts, and so would need one name for
  two. `wrap` meets it where two sections have parallel sides and a third
  does not, a square to a square to a circle.

## To settle in the build

- Holes. Each hole wraps the same way, but two holes that differ in size
  and place can wrap to a wall that leaves the outer one, or crosses
  another hole's. Nothing refuses it: the loft has no check that its walls
  keep clear of each other, and
  `work/lathe/self-overlapping-spines-build-and-validate.md` parks the
  one that would.

The designers' worked numbers are on PR 9154. For a 20 × 10 rectangle to
a centred circle: 4 triangles and 4 cone pieces, the struts at 0°, 90°,
180° and 270° on the circle. That body is
`sweep::test_support::rectangle_to_circle`: it stands at rest, holds the
hull's volume, meshes watertight, and comes back from STEP.
