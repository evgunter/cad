---
id: main-red-a-spline-seams-end-in-band-refuses-as-an-unsettled-spline-crossing
kind: issue
title: Main red, slow set: a spline seam's end in the band of the block's face refuses as an unsettled spline crossing, and the row wants an escalation
status: open
opened: 2026-12-24
priority: P3
cost: E
---

`sweep`'s
`a_block_an_epsilon_off_an_oblique_cut::a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`
(slow set, ε 1e-9) is red on main at `8d52454ceb0`. The row asserts
`BooleanError::Escalated`, and the union refuses
`SplineCrossingUnsettled` with a `Tangency`.

It is typed either way, and nothing panics, so what the row is for (an end that
is not held on the face as constructed there) still holds. The row landed with
PR 10354. Which later merge changed the refusal was not bisected.

## What would close it

Read which reader answers first now. If the new refusal names the same place,
the row takes it; if it hides the vertex in band behind a crossing that is not
there, that is the defect.

Found by EMBED's run of the whole slow set.
