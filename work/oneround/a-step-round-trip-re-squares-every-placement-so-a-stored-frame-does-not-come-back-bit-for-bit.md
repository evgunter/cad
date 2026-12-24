---
id: a-step-round-trip-re-squares-every-placement-so-a-stored-frame-does-not-come-back-bit-for-bit
kind: issue
title: A STEP round trip re-squares every placement, so a stored frame does not come back bit for bit
status: open
opened: 2026-12-19
---


Found by PR 9031's fix pass (ruling (i), the mint invariant at 8u). A
frame stored by the kernel, written to STEP and read back, does not come
back as the same twelve numbers.

**Why.** Export writes a placement's location, axis and reference
direction (`AXIS2_PLACEMENT_3D`), each component as its shortest
round-tripping decimal, so the file holds the stored `w` and `u` exactly.
Import rebuilds every placement through ISO 10303-42's `build_axes`, as
`RigidMotion::from_axis_and_reference`: the axis normalized and the
reference squared about it (`squared_about`, PR 9006's cross form). That
mint always squares; it does not keep an input that is already a rotation
to within the invariant. Squaring a frame that is already squared moves
its bits: over 200,000 drawn squared frames, `squared_about` of their own
`w` and `u` reproduced the twelve numbers in 11,744 and moved them in
187,710 (94%). This holds on main as well; it is not the keep threshold
(`measured_frame` is not on this path).

**What it would take.** The squaring mints keep inputs that already pass
the keep test (`measured_frame`'s exact Gram entries within
`KEPT_GRAM_DEFECT`, with `v = w × u` normalized as the squaring stores
it), and square only past it. Then a squared frame re-squared is kept, and
an exported frame reads back bit for bit. The cost is that every stated
frame already within the threshold (most frames a caller states from
near-unit, near-square directions) is stored as stated rather than
squared, so the bits of many frames move once, with the pins that read
them. PR 9031's `mint_rows::a_stored_frame_measured_again_keeps_its_bits`
holds `compose(identity)` and `to_affine → check_rigid`; a STEP round trip
would join it once the squaring keeps.
