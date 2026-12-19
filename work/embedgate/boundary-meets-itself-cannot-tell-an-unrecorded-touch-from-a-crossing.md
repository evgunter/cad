---
id: boundary-meets-itself-cannot-tell-an-unrecorded-touch-from-a-crossing
kind: issue
title: BoundaryMeetsItself cannot tell an unrecorded touch from a crossing, so a door's dropped record reaches the user as their geometry crossing itself
status: open
opened: 2026-12-06
priority: P3
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---


## Finding

Named by both designers of the self-contact fork (PR 8574,
2026-12-06). The engine's `Crosses` reads two faces meeting off every
tie; where a door built a touch and wrote no record (the ~135 slit,
keel and pinch rows of the gate's census), the user is told their
boundary meets itself, when the fault is the door's. Once doors record
(PR 5967's decisions 2 and 3), a cheap improvement: on a `Crosses`
witness, ask the census's self-touch reading at the witness, and where
it reads a rest name `UnrecordedContact` (the census's own finding)
instead.

## Measured on the gate's landing census (2026-12-15)

`closure.yml` on PR 9341 (run 49464544852) took `sweep::all` whole. Two
rows hand no record in on purpose and expect tier 3′ to discover the
touch: `face_face_touch::a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`
and `face_face_touch::the_void_and_material_pinches_read_alike_at_every_pose`
(`bridged_rod(.., carry: false)`, `crates/sweep/tests/face_face_touch.rs:941-957`).

- Main `adb627477f` builds the union. 3′ then refuses `UnrecordedContact {
  FaceFaceTangent }` at the plate's face and the rod's wall.
- On `embedgate/gate` `2cbeae2f3a` the union itself refuses.
  The finding is `BoundaryMeetsItself { faces: [5v1, 8v1] }`, with a witness 0 m apart:
  this row's shape, the user told their geometry crosses itself.
- That no door records the bridge's tangent line is
  `heldrecords/a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded`.
  Here the record is dropped by the test.

The body is not valid without its record: only the door and the kind
of the refusal moved. The two rows want re-pinning to the boolean's
refusal. Once this row lands, that refusal would be `UnrecordedContact`.

