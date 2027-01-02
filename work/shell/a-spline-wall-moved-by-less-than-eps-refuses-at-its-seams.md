---
id: a-spline-wall-moved-by-less-than-eps-refuses-at-its-seams
kind: issue
title: Offsetting a loft's wall by half a nanometre refuses at its seams, at 1e-6 too, where the moved wall is the old one to the band
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Moving one spline wall of a prism or of a twisted loft by 5e-10 along its
normal refuses at both of its seams with the walls beside it, at every ε. At
1e-6 the moved wall is the old one to the band, so each seam is where it was,
and nothing is there to find.

`crates/sweep/tests/offd_r1_probes.rs`,
`a_fitted_walls_rims_answer_for_themselves_behind_its_seams`, holds the
refusals, and `common::approx::assert_seam_verdict` names each. The seam is
read as the section of the moved fit and the held wall, traced from the old
seam's middle. At 1e-6 the trace settles inside the fit and is then lost at
its side: no crossing to end at (`CrossingUnmatched`), or a step-progress
decision in the band.

P2: the refusal is typed, and a move under ε is not an everyday edit. It is
what a parameter dragged through its old value gives.

## Done when

The move answers at 1e-6 with the old seam, or the page that governs the
offset says why a move under ε refuses, and the row holds that.
