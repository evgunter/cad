---
id: a-placeholder-bounds-nothing-is-spelled-in-five-region-readers
kind: issue
title: \"A placeholder bounds nothing\" is spelled in five region readers, which disagree on an outer loop that lifts to nothing
status: closed
opened: 2026-11-30
priority: P1
cost: M
refs: [lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass]
branch: onecopy/point-loops
closed: 2026-12-24
pr: 10446
---

Filed by SPLICE's `splice/leaf-wall-closed-lift` (PR 7872), from its
review. That PR added the fifth home and did not unify them.

## What

Each mid-operation reader of a face's region decides for itself what a
null edge whose ends are one point (`null::is_placeholder`), or a lone
vertex, contributes:

- `region::boundary` leaves every placeholder out of every loop, the outer
  one included. A face whose loops are all cycles of placeholders reads as
  boundaryless ("none for a face that covers its surface"). A lone outer
  vertex it refuses (`FaceView::area_loops`, `NoOutline`): the claim holds
  for placeholder cycles only.
- `sphere_region::sphere_face_region` calls `region::boundary` and
  restates the rule in its doc.
- `cover::boundary_cover` hulls a placeholder's one point into the cover,
  as it does a lone vertex.
- `solid_contain::point_in_face` reads a lone-vertex ring as a graze point
  within the band and as nothing outside it.
- `spline_trim::Trim::of` (PR 7872) leaves out a ring that lifts to no
  row (a lone vertex, or placeholders alone), but refuses an outer loop
  that lifts to none (`TrimChart::chain`, `SplineTrimGap::NoClosedLift`).

On a face whose outer loop is placeholders alone, `region::boundary` and
the spline trim disagree: the one reads the whole surface, the other
refuses. Each reader's own doc decides the case. No one rule is stated
that they read.

## What would close it

One statement of what a point loop (lone vertex, or placeholders alone)
bounds, in the outer and the ring role, read by each of the five. Decide
the outer-loop case once. The trim's refusal is the fail-loud reading;
the region's "covers its surface" may be right only where the face really
is a closed surface.

## What closed it

`live.rs` reads a loop once, as one with extent, one point, or one whose
curve has not arrived. An outer loop with no extent leaves the face with
no outline (`NoOutline`), and a ring that is one point bounds no area.
Every area reader takes `AreaCycle`, which exists only for a loop with
extent.
