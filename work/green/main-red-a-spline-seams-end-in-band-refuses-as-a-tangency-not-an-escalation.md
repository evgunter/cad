---
id: main-red-a-spline-seams-end-in-band-refuses-as-a-tangency-not-an-escalation
kind: issue
title: Main red (slow set): a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed gets SplineCrossingUnsettled, not Escalated
status: open
opened: 2026-12-24
---


Found 2026-12-24 by SPLICE's joined-run lane (PR 10816), running `sweep`'s slow set. The row is red on main `976e0cd05` with the same answer, so that PR did not cause it.

`crates/sweep/tests/a_block_an_epsilon_off_an_oblique_cut.rs`, `a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`, at ε 1e-9: the union refuses typed, as `SplineCrossingUnsettled { why: Tangency }`, and the row asks for `Escalated`. No volume is wrong. Not bisected: whether the row's expectation or the refusal's kind moved is open. The gate's profile leaves the row out, so no PR run shows it.
