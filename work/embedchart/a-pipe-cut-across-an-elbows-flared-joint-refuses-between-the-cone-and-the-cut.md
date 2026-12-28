---
id: a-pipe-cut-across-an-elbows-flared-joint-refuses-between-the-cone-and-the-cut
kind: issue
title: A pipe cut by a plane across the joint of an elbow and a flared leg is refused between the cone and the cut's plane
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

An elbow of a ring torus (`R = 2`, `r = 0.5`, 1.5 rad) joined with a leg a metre
long, less a block whose near side is a plane along the torus's axis, across the
joint. The body of `crates/sweep/tests/a_pipe_cut_across_its_elbows_joint.rs`,
its leg a cone's frustum and not a cylinder. `f64`, ε 1e-9, every face, 65,536
pairs:

| the leg's far radius | less the block, and within it |
|---|---|
| 0.5, a cylinder | all 8 cuts `Embedded` |
| 0.3, a taper | all 8 `Embedded` |
| 0.7, a flare | all 8 refused `Uncertified`, `Departure`, depth 40 spent, 391 to 658 splits |

The flare's pair is the cone and the cut's plane, across the conic they share
(planes at 1.2 and 0.7 from the axis, leaning either way, each subtracted and
intersected).

## Traced (2026-12-28, on PR 10438 with main)

In cells that hold the vertex where the ellipse meets the joint's circle, both faces
are presented and no carrier signs either:

- the cone's carrier cannot sign the cut's face. The joint is concave, so that face's
  corner is reflex and its side runs on along the spiric, which is not on the cone. At
  the taper the corner is convex, and this carrier certifies;
- the cut's plane could sign the cone. The cone's ellipse is read by its enclosures,
  so it needs tier 3's fact that it lies on the plane (`edges_on_its_surface`). None is
  kept: a conic certified by a closed form's residual hands on no distance. On this
  body the spiric alone keeps the fact, on the torus.

So this is one body of
`an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact`,
which has the cure. A cone face's window that ends where the face does (PR 12015)
does not change it.

## What a fix needs

That row's bound for a conic on its plane. The eight flared cuts here are then its
bodies, and the eight tapered ones the control.
