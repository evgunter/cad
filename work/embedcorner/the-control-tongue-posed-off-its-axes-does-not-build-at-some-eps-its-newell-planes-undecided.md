---
id: the-control-tongue-posed-off-its-axes-does-not-build-at-some-eps-its-newell-planes-undecided
kind: issue
title: The control tongue turned, moved a hundred units out, or mirrored does not build at some ε and scalar: a face's Newell plane is undecided at the rounded corners
status: open
opened: 2026-12-17
priority: P3
cost: M
---

## Finding (embedcorner/tongue-needle, 2026-12-17)

`tongue_rows::*::the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds`
builds the control tongue in five poses: as built; turned about (1, 2, 3)
by 0.9; a hundred units out; at non-dyadic coordinates; and mirrored
across a generic plane. Some of the posed bodies do not build. The
builder refuses a face's plane: `newell_plane_residual` at `Interval`,
and `NotPlanar { vertex: 0 }` at `f64`. Which poses fail depends on ε
and on the scalar (measured on `5e761767d9`, in CI and locally):

| ε | f64 | Interval |
|---|---|---|
| default | all build | turned, a hundred out, mirrored refused |
| 1e-6 | all build | all build |
| 1e-12 | turned, mirrored refused | turned, a hundred out, non-dyadic, mirrored refused |

The body as built builds everywhere, so the needle's tip refusal is
pinned there in every case. In the posed bodies the row accepts either
outcome, since a pose that the builder refuses never reaches the
certificate. The cause is not traced. The tongue carries a 1e-7 sliver
(`G`) and walls whose corners, once rounded in a pose, may leave a
four-cornered face's Newell residual inside the band. Fixing it would
let the posed needle rows run at every ε. The fix is one of these:

- build the poses by a construction that keeps each face planar
  exactly, for example by posing the planes and intersecting them;
- find which face fails and give it fewer corners.

## 2026-12-22: narrowed by `newell_plane`'s well-conditioned crosses (PR 9759)

`geom_brep::newell_plane` now sums its cross products about the first
vertex, and crosses each fan triangle at its vertex opposite its longest
edge (`work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md`). Measured
locally with CI's build settings
(`tongue_rows::*::the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds`):

- at the default ε and at 1e-6, all five poses build at both scalars;
- at 1e-12, three of five build at both scalars. The pose turned about
  `(1, 2, 3)` by 0.9 and the pose mirrored across a generic plane are
  still refused at the Newell plane.

Before, the default ε built two at `Interval`, and 1e-12 built only the
body as built at `Interval`. What stays open is those two poses at 1e-12.
