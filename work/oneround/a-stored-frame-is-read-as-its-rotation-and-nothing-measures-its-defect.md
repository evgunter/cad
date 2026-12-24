---
id: a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect
kind: unit
title: At f64 a stored frame is read as its rotation: Frame::rounding, the charges built on it and Frame::square are deleted
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/frame-rotation
refs: [8299, 7323, 7006]
closed: 2026-12-24
pr: 9031
---


## The unit

The census's sixth question (a stored frame's orthonormality defect),
weighed by two designers on 2026-12-11, who agree. A frame means one
rotation, the polar factor of its stored axes. At `f64` a reader reads
the stored axes as that rotation and nothing measures how far they sit
from it; at `Interval` the frame is the enclosure of its polar factor
(`Frame::map_scalar`), and that enclosure is the bound.

The reading it replaces ("a reader that levers a frame charges these in
place of reading the frame's convention off its entries", cited in code
as fork 274 decision 1) was written by PR 7323 (`84e9dd4672`), which had
no comment or review and was not an `[ev]` PR. What Ev approved for fork
274 (PR 7006) is `[scalars]`'s sentence that a claim is held as the
claim it is and no gate reads it back from its entries.

1. Deleted: `RigidMotion::rounding` and `Frame::rounding` (the exact
   oracle stays in test support, to test the mints);
   `CircleSphereHarmonic::frame_error` and its `with_charge` readers;
   `pcurve_cache::frame_defect`, `EnvelopeTerm::Frame` and the
   orthonormalised twin (`orthonormal_chart`), if the lemma reads
   soundly on the stored chart; `Frame::square` and `SquareFrame`, whose
   readers read the stored axes (one of them decides
   `COC_SEAM_OFF_AXIS` on a width that is 1 by the type: a refusal that
   cannot fire).
2. What the deletion rests on is pinned: every mint of a `RigidMotion`
   stores axes within a fixed few rounding units of a rotation, tested
   per mint against the oracle. The lane found this false of the
   squaring mints (about `u/width` for a reference near the axis); the
   unit `the-squaring-mints-form-the-seam-as-a-cross-product` makes it
   true, and this unit stacks on its branch.
3. Not this unit: `measured_frame`'s keep-or-re-square decision, which
   reads a rounding charge at `f64` (the census's Q7, a rigid motion is
   never exactly rigid); the second harmonic's amplitude that rides
   `Rounded.error` into `widest_bound` and `weighted_bound`
   (`curve_face::pose::lane_first_as`), a geometric range and not
   rounding, which goes with the harmonic unit.

## Tier

M. A single FULL review on Fable 5.2: a term leaves the pcurve
certifier's envelope, and the claim that the lemma stays sound on the
stored chart has to be checked, not read.
