---
id: main-red-two-rods-touching-along-a-ruling-are-refused-where-one-is-very-short
kind: issue
title: Main red: two rods touching along a ruling, one very short, are refused as a kernel fault since 2026-12-26
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-28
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
plane by less than ε over a length as short as the rod is tall. **At ε 1e-6
that is a body someone could draw**: at radius 0.5 m the rod is refused at 1 mm
and below, and builds at 3 mm. At 1e-5 m it is refused at every seam there, as
an undecided contact, which is another answer and was not compared with main
before the change. The 1e-6 figures are at `b2846c74bc9`, below.

**Since PR 10478** (SECTARMS, "A corner is cut clear of what it is read
against", merge `b2846c74bc9`, 2026-12-26). Bisected over main's merges at the
default ε: the test passes at `90abbea09f6` and fails at that
merge. The merges between the two touch `step-import` and the demos alone. It passes at all
three ε in that morning's nightly (run 51902506956, `8ac85a28f1`).

**Where to look.** By reading its diff only, and not traced: a vertex pair's
corners are now divided by `star::place` before they are read
(`crates/topo/src/star/place.rs`; `PairStars` in
`crates/topo/src/boolean/sectors.rs`), so the half-walls on the shared line may
be divided otherwise than they were, and one side's record lost. The same rods
were refused until 2026-12-18, when a sector's second order was read over the
short rod's height, and cured then
(`work/heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase.md`).

`cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase)'`

## Closed (GREEN, lane B, round 12)

Still red on main `8d9204a1f14` (run locally) at the default ε and at 1e-6, with the same `ClassificationInvariant` at h = 3e-5 and seam phases (0, 0); green at the least ε. The bisect above stands (SECTARMS's PR 10478). The PR does not mention the row, and a body that built and is now refused as a kernel fault is no deliberate move, so it is not re-blessed. Pinned at the default ε and 1e-6 at main's reading on SECTARMS's `two-rods-touching-along-a-ruling-one-very-short-refuse-as-a-kernel-fault-since-pr-10478` (P2), which carries this row's findings. None of it traces to nearpoint.
