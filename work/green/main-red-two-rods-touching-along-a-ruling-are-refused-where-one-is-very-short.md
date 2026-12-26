---
id: main-red-two-rods-touching-along-a-ruling-are-refused-where-one-is-very-short
kind: issue
title: Main red: two rods touching along a ruling, one very short, are refused as a kernel fault since 2026-12-26
status: open
opened: 2026-12-26
priority: P1
---


`union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`
(`crates/editor-core/tests/union_fold_face_face_touch.rs:797`, slow set)
fails on main at `6d6e2c69068`, at the default ε. The union of two rods of
radius 0.5 m that touch along a line, one 1 m tall and the other 3e-5 m, is
refused with `ClassificationInvariant`, "odd number of surviving crossing
records at a vertex pair". It is a body that built and is now refused as a
fault of the kernel.

**Which bodies.** Measured there at ε 1e-9, over rods of radius 0.5 m and
0.01 m, the second rod's height from 1 m down to 1e-6 m, and the seams of each
turned by 0 or a quarter turn:

- It is refused only where both rods have a seam on the line that they touch
  along. With either seam a quarter turn away it builds at every height.
- At radius 0.5 m it is refused at 3e-5 m and below, and builds at 1e-4 m. At
  radius 0.01 m it is refused at 1e-6 m, and builds at 1e-5 m.

Both fit a height of about √(2·r·ε): below that, the wall leaves its tangent
plane by less than ε over a length as short as the rod is tall. By that reading,
which is not measured, the height is about 1 mm for rods a metre across at ε
1e-6.

**Since when.** It passes at all three ε in the nightly of 2026-12-26 (run
51902506956, `8ac85a28f1`), and at `7fea6952022` (PR 10991) that day, the
default ε. So a merge of 2026-12-26 between `7fea6952022` and `6d6e2c69068`
turned it.

**Before.** The same rods were refused until 2026-12-18 and cured then
(`work/heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase.md`):
a sector's second order is read at how far both faces run beside each other,
and not over the short rod's height. A reader that takes the short length again
would do this. That is a guess, and no code was read for it.

`cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase)'`
