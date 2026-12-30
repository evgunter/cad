---
id: a-steep-planes-section-of-a-closed-spline-wall-loses-a-branch
kind: issue
title: A steep half space 100 degrees round a closed spline wall refuses: the march finds no crossing to end a branch at
status: open
opened: 2026-12-26
priority: P2
---


Found by the drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`.

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.2, 0.7), tol)`. All runs are on main at `9c4e2be5cbd`, `topo::subtract(solid, partner)`.
The partner is the half space through (0, 0, 0.5) whose normal is
`(sin 1.2 · cos 100°, sin 1.2 · sin 100°, cos 1.2)`. At ε 1e-6:

`GermSectionUnbuilt { why: Refused(Unaccounted { cause: "ssi: the branch from
the wall's u = high side at parameter 9.46649441865274e-1 found no crossing of
the wall's boundary to end at: the march lost the branch" }) }`.

Its mirror image at 80° refuses otherwise
(`a-steep-planes-section-of-a-closed-spline-wall-lists-a-branch-of-no-length`).
Whether the two are one cause is not known. Not traced; run at 1e-6 alone.

Done when the pose builds with its volume against a second path.

**2026-12-30**, main with PR 12285: at 1e-6 the pose refuses alike, and so does
its image at 280°. At 1e-9 and 1.37e-12 both build with the right volume. The
80° pose is traced, and its cause is another: the march there ends at once, with
no crossing missed.
