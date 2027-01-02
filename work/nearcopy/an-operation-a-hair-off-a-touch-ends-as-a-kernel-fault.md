---
id: an-operation-a-hair-off-a-touch-ends-as-a-kernel-fault
kind: issue
title: An operation a hair off a touch ends as ClassificationInvariant, a kernel fault
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**Demonstrated by the review of PR 11907, not run again here.** Of 7,392 drawn `f64` operations whose bodies stand
3e-8 to 1e-4 off a touch or an end, 24 changed their error when the glue door stopped gluing faces that stand apart. In
seven scenes a typed `CurvedPierceUnsupported` became `ClassificationInvariant`, which the enum's doc calls a kernel
bug, with nothing open: "single-on-edge crossing without a flanking record", or "odd number of surviving crossing
records at a vertex pair". In an eighth it became `GermSectionUnbuilt`, and one operation gives `EdgeUndescribed`.

**The false glue hid it, and did not cause it.** An operation that refused for another reason went no further.

**The least pose:** half a disc of radius 0.5 about (1.5, 1.75), z from 0 to 1.0001, and a rod of radius 0.25 about
(1.25, 1.75), z from 1 to 2. All of the union, the intersection and the first less the second end so.

**On main before that PR too:** `editor-core`'s `union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`
is red in the nightly of 2026-12-27 and on the PR's head, in the same words. Two rods 0.00003 off a touch, seam phases
(0, 0): "odd number of surviving crossing records at a vertex pair".

The probe is `probe/review-11907/hunt.rs` on `review/a-tangent-glue-where-faces-meet` (`TIGHT=1`).

**A box side a hair off a leaned rod's wall ends so too** (from LATHE, 2026-12-28): `ClassificationInvariant`, "a line whose
ends straddle a plane face's plane was answered with no crossing strictly inside it and no window". A rod of radius 1 and
length 2 from the origin, turned by atan(1e-3) about `(-sin 0.4, cos 0.4, 0)`, and the box
`(-0.3, 1) × (-0.4, 0.7) × (0.6, 1.5)`, whose side at x = 1 stands along its wall: all three operations at ε = 1e-6. At
1.37e-12 it is the turn 1e-7. An elliptic wall leaned alike does it at 1e-7, with both bodies turned.

**Closes when** the pose builds or refuses by what it could not read, with a row, and the eight scenes and the two rods with it.
