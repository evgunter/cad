---
id: main-red-a-spline-seams-end-in-band-refuses-as-an-unsettled-crossing
kind: issue
title: Main red (slow set): a spline seam's end in band of the face it lies in refuses SplineCrossingUnsettled, and the row expects Escalated
status: open
opened: 2026-12-25
---


Red on clean main at `e9f793988fb`, at ε = 1e-9:

    CAD_TOLERANCE_EPS=1e-9 cargo nextest run -p sweep --test all \
      -E 'test(a_spline_seams_end_in_band)'

`crates/sweep/tests/a_block_an_epsilon_off_an_oblique_cut.rs:179`,
`a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`: "the
union escalates: Err(SplineCrossingUnsettled { operand: A, edge:
EdgeKey(7v1), face: FaceKey(4v1), face_of: B, why: Tangency })". The row
expects `BooleanError::Escalated`. At the other two ε the row stands
down, so only 1e-9 shows it. It is on the slow list, so no per-PR run
does.

The answer is still a typed refusal, and nothing panics, which is what
the row was written against. Either the crossing's reading now stops
before the end's band is asked, and the row should take both names, or
the end in band should be read first. Not traced: the merge that turned
it red.

Found by the lane on a spline wall touching a plane, whose branch reads
the same there.
