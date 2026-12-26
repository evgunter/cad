---
id: a-padded-bands-refusal-offers-a-tolerance-that-does-not-decide
kind: issue
title: A padded band's refusal offers a tolerance too large to decide it: Band::tolerance_deciding divides by escalate/zero
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-padded-band-reaches-a-band-width-and-the-split-twinned-three-spellings]
---

## What

`Band::tolerance_deciding` (`crates/geom-core/src/predicate.rs`) works out
the tolerance a refusal offers to tighten below as `|m| / k()`, with
`k() = escalate / zero`. That is right for the run's band `(ε, Kε)`, whose
two edges scale with ε. `Band::padded(pad)` builds `(ε + pad, Kε + pad)`,
whose `escalate / zero` is less than K, so the offer is too large: a user
who tightens below one can still be refused.

By hand, with the pad equal to ε (a fit's, `FitAllowance::of`) and K = 10:
the band is `(2ε, 11ε)`, its ratio 5.5, and the offer `|m| / 5.5`. The
reading is decided only where `11ε' <= |m|`, at `|m| / 11`, half the
offer. A pad that does not shrink with ε decides at `(|m| - pad) / K`, and
at no tolerance where `|m| <= pad`.

`FitAllowance::positive_band` moves the escalation alone, `(ε, Kε + pad)`,
so its ratio is above K. With the pad equal to ε its offer is right.

## Does such a refusal reach a user?

Not shown. The refusals do; the offer does not, on the routes traced by
reading, but for one that is open.

`pair_section.rs` decides `SectionSiteRead::CutEndAtEnd` at
`band.padded(b.pad)` and escalates with that reading
(`CarryError::Escalated`):

- the Boolean passes it on as `Coincide::Section`, whose ending is a
  lever, with no offer;
- the split (`splitting/wall_runs.rs`) ends it in a lever too;
- the offset (`offset_derive.rs` `section_marched`, then
  `ReplaceFaceError::Escalated`) ends every undecided reading in
  `Indeterminate::ending`, **which writes the offer**. Whether an offset's
  section is ever read at a listed cut end was not traced. This is the
  open one.

`pcurves/decision.rs` refuses with `PcurveJointRead::FitGap`'s padded
reading as `UndecidedPcurve::Gap`, which ends in a lever.

`region.rs` `past_twice_the_band`, `pcurves/decision.rs`'s `JointRoom` and
`section_cert.rs`'s side test drop the reading for a plain no.

Not traced: `pair_section.rs`'s foot (`foot_within` and `foot` at the
padded band), `spline_implicit.rs`'s section band, and
`FitAllowance::clearance_band` in `spline_trim.rs` and
`spline_trim/loops.rs`.

## Owed

An offer worked out from what the band was built from (ε, K and the pad),
or none where the band is padded, with a row that pads a band and checks
that a tolerance just below the offer decides the margin.

Found by the designers weighing the k-lint margin question, 2026-12-26.
