---
id: main-red-a-spline-seams-end-in-band-refuses-spline-crossing-unsettled-not-escalated
kind: issue
title: Main red (slow set): a spline seam's end in band of the face it lies in refuses SplineCrossingUnsettled where the row asks for Escalated
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

`crates/sweep/tests/a_block_an_epsilon_off_an_oblique_cut.rs`,
`a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`, is red at
f64 at the default ε. It asks that the union refuse `BooleanError::Escalated`,
and gets

    SplineCrossingUnsettled { operand: A, edge: EdgeKey(7v1),
      face: FaceKey(4v1), face_of: B, why: Tangency }

Read on 2026-12-24 on main at `6b6cb22312f`, and again with main at
`d169c17fcef` merged into PR 10808. That PR changes only the embedding
certificate, which the union does not reach here, and the row is red with its
change switched off too. The row is in the slow set, so no PR's gate runs it.
Which commit moved it was not traced.

The body still refuses, by type. What is open is which refusal is right: the
row's doc says the seam's end in the band is what refuses, and the answer now
names a tangent crossing that did not settle.
