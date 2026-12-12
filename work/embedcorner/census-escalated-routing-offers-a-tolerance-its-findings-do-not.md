---
id: census-escalated-routing-offers-a-tolerance-its-findings-do-not
kind: issue
title: a gate refusal whose every finding is a census reading in band is routed to BooleanError::Escalated{Census}, standing Margin and offering a tolerance, where its findings' own words offer only a move and stand InBand
status: open
opened: 2026-12-09
priority: P3
cost: C
---


Filed 2026-12-09 by the EMBEDCORNER gate-standing lane, from R1's re-review of PR 8269 (m6, `review/gate-standing-fix.md` on `embedcorner/review-gate-standing-fix` at `579b3e941e`).

## Finding

Main's `BooleanError::result_refused` (`crates/topo/src/boolean/mod.rs`) routes a gate refusal every finding of which is a census reading in band (`NotFinished::census_escalation`, `crates/topo/src/finish.rs`) to `BooleanError::Escalated { decision: BooleanDecision::Census(_), diag }`, which stands `Refusal::Margin(diag)` and so offers "tighten the tolerance below …".

PR 8269 stands those same findings (`ValidationError::CensusEscalated` off span precision, the contact certifier's and chart region's escalations) as their words read: the move lever alone (`too_close`), "no one decision's margin gives a tolerance" (D4 ¶1 (i)), so `InBand`. On the PR's head the boolean answers `Margin` where its own findings answer `InBand`: the 8 glued-line refusals of `sweep`'s `a_touch_on_a_glued_tangent_line_reads_the_glues_decision` were logged `InBand` at `result_refused`, then routed.

## Fix

`Escalated { decision: Census(_) }`'s standing reads the census decision's own ending (the move for a touch or a region overlap, the span-precision lever for a span overlap) rather than `Margin(diag)`; or the census escalation is routed only where its ending offers a tolerance.
