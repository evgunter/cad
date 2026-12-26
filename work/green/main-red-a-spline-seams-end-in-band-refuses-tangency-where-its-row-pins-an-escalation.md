---
id: main-red-a-spline-seams-end-in-band-refuses-tangency-where-its-row-pins-an-escalation
kind: issue
title: main red: sweep's a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed pins an escalation, and the union refuses SplineCrossingUnsettled (tangency)
status: open
opened: 2026-12-24
priority: P2
cost: E
---

(SECTARMS implementer, PR 10853, which does not cause it: the message is
the same with main's exit matching switched back in.)

## Finding

`a_block_an_epsilon_off_an_oblique_cut::a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`
(`crates/sweep/tests/a_block_an_epsilon_off_an_oblique_cut.rs:179`), a
slow row, is red at ε 1e-9 on the code of main `140f6db627d`:

    the union escalates: Err(SplineCrossingUnsettled { operand: A,
    edge: EdgeKey(7v1), face: FaceKey(4v1), face_of: B, why: Tangency })

The row asserts `BooleanError::Escalated`. The refusal is still typed and
nothing is built wrong, so what is in question is which refusal the pose
should give. The seam lies along the block's face to within its band, and
its end is in band of that face.

Not traced: the change that moved the refusal. The row landed on
2026-12-24 with commit `41f466b9ee4`.

## Done when

The refusal that this pose should give is decided from the two readings
(the end in band of the face, the seam's crossing with it unsettled), and
the row holds it at ε 1e-9.
