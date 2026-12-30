---
id: a-brick-less-a-closed-spline-wall-across-its-seam-does-not-mesh
kind: issue
title: A brick less a closed spline wall that it crosses at the seam builds and does not mesh
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
branch: tesslane/a-loop-across-a-closed-walls-seam-meshes
---

Found by a drive of PR 11649's change, on that PR's branch.

## What

The brick `(0.7, 2.0) × (−0.21, 0.23) × (0.3, 0.72)` less a barrel whose spline wall is
closed, with its seam at `y = 0` on the brick's side
(`topo::test_support::barrel_solid` of `barrel(1.0, 0.0)`, and of
`straight_barrel()`). At ε 1e-9 the difference builds, finishes, and holds the
volume it should: 0.160021782 against 0.160022111 for the barrel, 0.186290753
against 0.186290789 for the straight one, both within the drive's own error.

`mesh::tessellate` refuses both with `PinchWedge` (`crates/mesh/src/types.rs`), which
says that a face's boundary passes several vertices at one point. The
barrel less the brick, their union and their intersection mesh, each closed and with
the body's volume.

**Not traced**: which face it is, and whether its loop does pass one point twice.
The first place to look is the face the wall leaves in the brick, whose loop crosses
the seam. Not run at another ε.
