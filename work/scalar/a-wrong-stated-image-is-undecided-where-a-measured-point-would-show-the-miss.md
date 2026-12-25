---
id: a-wrong-stated-image-is-undecided-where-a-measured-point-would-show-the-miss
kind: issue
title: A wrong stated image is undecided where a measured point would show the miss
status: open
opened: 2026-12-25
priority: P2
cost: M
---

A stated image that is wrong between samples, a row moved by a whole
period or off its deck, and a pole end stated off the pole are each
refused by an envelope term alone. That term is an upper bound, so it
shows no miss, and `envelope_verdict`
(`crates/geom-brep/src/pcurve_cache.rs`) answers
`PcurveCertifyError::Escalated` at the term. Nothing wrong certifies. But
at the box scalars the drive splits on that answer, and no split ends it:
a wrong row is as wrong over every half.

A point of the pair at which the residual was measured would show the
miss, and would end it at once. `closed_bound::verdict` already does this
for the closed forms (`PcurveCertifyError::MissLocated`). The fidelity
terms of the projected and harmonic images
(`pcurve_cache/projected.rs`, `EnvelopeTerm::{Fidelity, FidelityU,
FidelityV}`) have no such point to hand.

The rows that hold the undecided answer today, and would hold the shown
miss: `a_loop_moved_a_whole_period_is_no_rows`
(`crates/topo/tests/at_rest_pcurve_rows.rs`),
`a_pole_end_stated_off_the_pole_refuses` and
`a_projected_row_off_its_deck_refuses`
(`crates/topo/tests/m6_3_chart_completion.rs`),
`a_row_restated_a_whole_period_over_is_no_row` and
`a_loop_moved_a_period_over_is_no_rows`
(`crates/sweep/tests/at_rest_pcurve_faces.rs`), and
`a_tampered_branch_is_refused_at_rest`
(`crates/sweep/tests/m5_pr6_pcurves.rs`).

## What a caller at `f64` reads

No leaf is split there. The refusal says that the check escalated, with
the ends `[0, bound]`, and ends "Recourse: loosen the tolerance, …"
(`KERNEL_LIMIT_RECOURSE`), as `Unsized::Bound`
(`crates/geom-brep/src/recourse.rs`) does on every arm that can be read.
No tolerance helps a row that is a period over. The ending was the same
when the refusal was `ResidualExceeded`, since `PcurveCheck::routing`
sends every envelope term there; a shown miss would not take it.

## Why P2

Only a defective body, or a file that states a wrong image, reaches it. It
is refused, which is right, and the advice was as wrong before the bound
was told as undecided.

## Done when

A fidelity term that a measured point shows missed answers the shown miss,
at every scalar, and that refusal names the image as wrong and does not
advise the tolerance.
