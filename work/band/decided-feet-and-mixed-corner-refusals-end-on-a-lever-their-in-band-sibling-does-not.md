---
id: decided-feet-and-mixed-corner-refusals-end-on-a-lever-their-in-band-sibling-does-not
kind: issue
title: blend: FeetCross and ObliqueMixedCorner end on a lever their in-band escalation does not (D4 ¶1 (iv))
status: open
opened: 2026-12-09
priority: P3
cost: E
---


(VERDICT, fix pass on PR 8814 `verdict/blend-payloads`: a sweep for the
lever split that pass converged on `UnbuiltEnd::DependentNormals`.)

## What

D4 ¶1 (iv): a definite arm tells the same story, with the same lever,
as its in-band sibling. Two of the blend's decided refusals do not:

- **Feet crossing.** `UnbuiltEnd::FeetCross` ends on
  `FEET_CROSS_RECOURSE` ("the size is too large for this edge …",
  `UnbuiltEnd::recourse` in `crates/sweep/src/blend/mod.rs`), led into
  `BlendDecision::CutOffFeet.recourse_with` by `UnbuiltEnd::decided`.
  The same decision's in-band escalation ends on
  `BlendDecision::CutOffFeet.lever()`, which is `FILLET3_CORNER_RECOURSE`
  ("end the blend at a flat-faced corner …"). The feet-order meter is
  read after the corner's configuration is settled, so the corner
  sentence names nothing the decision turned on; `FEET_CROSS_RECOURSE`
  looks like the decision's real lever.
- **Oblique mixed corner.** `BlendError::ObliqueMixedCorner` ends on
  `FILLET3_MIXED_CORNER_RECOURSE` (`battery::mixed_corner_square`). Its
  decision, `fillet3_cap_transverse`, escalates in band on
  `FILLET3_CAP_TILT_RECOURSE`, whose "or tilt it clearly off square,
  where the band ends in an ellipse" is false at a mixed corner, which
  is built only square. The in-band arm at that site needs the mixed
  corner's lever, which means the escalation has to know its site, or
  the corner needs a decision of its own.

## Repair shape

Give `CutOffFeet` the feet's lever (and check the followability rows
that hold `FILLET3_CORNER_RECOURSE` to an in-band feet escalation), and
split the mixed corner's tilt reading from the cap's, or route its
escalation by site, so each in-band arm leads with its definite
sibling's lever. Pin each pair the way
`m5_pr12_refusals::trio_corner_independence` pins the corner's: the
definite and the in-band render both contain the whole lever constant.
