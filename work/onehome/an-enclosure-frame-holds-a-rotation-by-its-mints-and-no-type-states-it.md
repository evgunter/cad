---
id: an-enclosure-frame-holds-a-rotation-by-its-mints-and-no-type-states-it
kind: issue
title: A frame at an enclosure scalar holds a rotation because every mint makes one; no type states it, and the conic readers' meet rests on it
status: open
opened: 2026-12-01
priority: P2
cost: M
---

Filed by ONEROUND for PR 7543 (`oneround/conic-pair-readers`), from its second delta read (`analysis/oneround/conic-pair-readers/delta2-report.md` on `oneround/conic-pair-readers-review` at `4dc4409c1`, m3 and E1).

## What rests on it

`curve_pair::pose::nearer_by_belly` (`crates/geom-brep/src/curve_pair/pose.rs`) meets two readings of a conic's belly at an enclosure scalar through `Real::meet_readings`: `Conic::belly_along`, read from the stored point, axis and seam, and the height's own reach `min(hi, −lo)` from `Height::extremes`. Over a box of frames those are one formula in ℝ only at the box's orthonormal members. So the meet is sound because every box handed to the readers holds a rotation, and both ranges then share that rotation's value whatever their widths. `meet_readings` panics on disjoint readings, so a box with no rotation in it is a kernel panic, not a wrong answer.

**At a dual over an enclosure too, since 2026-12-24.** `Dual::meet_readings` meets on the value channel, so at `Dual<Interval>` this reader and the belly meet in `crates/topo/src/shell.rs` rest on the frames a dual build mints: a frame whose value channel holds no rotation is a kernel panic there as well.

## The mints read (the review's list, `likely`, not exhaustive)

- `RigidMotion::map_scalar` across witnesses (`crates/geom-core/src/linalg/rigid_motion.rs`, about line 1612): `U::enclose_rotation` on the stored columns, the polar factor's enclosure (`Interval::enclose_rotation`, `crates/geom-core/src/interval.rs`).
- `RigidMotion::squared` through `squared_as_stated`: the polar factor's enclosure.
- `RigidMotion::squared_about`: squares at the scalar.
- The exact axis mints (`identity`, `world`, `axes_*`, `half_turn_*`, `turned`): orthonormal points.

The review built the `Interval` conic four ways (`map_scalar`; `Ellipse::anchored` at `Interval` from point inputs; from directions an ulp wide; lifted after a re-seam), 9,408 pairs over 8 sections and 294 planes each. It found 0 disjoint (`review3/probe_meet.rs`, `review3/out/meet.txt`).

## What is missing

No type says "an enclosure frame holds a rotation". `RigidMotion<T>`'s columns are `UnitVec3::by_construction` at any scalar, and its debug assertion in `map_scalar` only names the poison arm. A mint written later that builds a `RigidMotion<Interval>` from columns not enclosing an orthonormal triple would type-check, and the readers above would meet readings of two different reals.

## Done when

Either the claim is a type, or a debug assertion at the readers. For a type, something like a witness that a `RigidMotion<T: enclosure>` came from one of the mints above. The second option is weaker: it would check at the readers that the stated columns' Gram matrix encloses the identity. `nearer_by_belly`'s docs then cite that witness rather than this row.
