---
id: wrappers-that-flatten-a-pcurve-certify-error-end-it-by-their-own-decision
kind: issue
title: Three wrappers flatten a PcurveCertifyError and end it by their own decision, not the arm's
status: open
opened: 2026-11-03
priority: P3
cost: M
---


(PCERT implementer, from the §5 sweep of `pcurve-certify-error-arms-with-no-ending`,
branch `pcert/certify-arms-end`.)

## What

`PcurveCertifyError::ending` now names one decision per arm, and every
door that nests the refusal whole (`read_at`, `render`) ends it by that
decision. Three wrappers do not nest it: they translate it into an arm of
their own enum, which then ends by the wrapper's decision, whatever the
pcurve arm's was.

- `geom_brep::certify`'s `mint_refusal` (`crates/geom-brep/src/certify.rs`,
  the grouped arm ending `=> CertifyError::ChartImageUnavailable`) folds
  22 arms into `ChartImageUnavailable` (21 on main `82938e97`, and
  `FittedGradeAtClosedFormDoor`, new on this branch), which ends by
  `CertCheck::ChartImage` (`CertifyError::decision`) on its definite
  arm. A lane gap (`UnsupportedChart`, `IsoUnsupported`,
  `ChartWindingUnsupported`), a stored contradiction (`ImageMismatch`,
  `WindingMismatch`), a lever on the input (`CarrierDomain`,
  `FittedLaneUnsupported`) and a check's refused arm (`ResidualExceeded`,
  `IntervalNotForward`) all end alike. So does `FittedEscalated`, an
  undecided SSI reading, which the fold turns into a definite refusal.
- `AnalyticRung3Refusal::of_offset` (`crates/geom-brep/src/edge_nurbs.rs`)
  ends every arm but the escalation, the carrier enclosure and the
  sector in `_ => Self::NoOffsetBound`.
- `chord_join`'s `run_image_refusal` (`crates/topo/src/chord_join.rs`)
  ends every arm but a lane gap, an incidence read and an escalation in
  `_ => SplitJoinError::SectionInvariant` (the join's invariant break).

A fourth, `certify.rs`'s `row_image_refusal`, keeps only
`PcurveCertifyError::refused_check` and re-decides the row by the edge
check it restates (`RowRefusal::decision`, `arc_rim_check`); a refusal no
check owns reads as `PlaneNurbsHull`. That is a re-reading by the edge's
own checks, not a lost ending, but its `None` arm is the same grouping.

## Repair shape

Decide per wrapper whether the pcurve arm's decision is the one its door
should end by. Where it is, nest the refusal whole (or carry its
`PcurveCertifyError::ending` through `render(at)`); where the wrapper's
decision is the right one, say so at the arm and make the match
exhaustive by variant.

## Also: the boolean loop walk's routing

`boolean::ops::walk_certify_refusal` (`crates/topo/src/boolean/ops.rs`)
routes `SectorRefused` as `WalkRefusal::Unread`. Since this branch, that
arm is check 4's sector condition on a stored piece, ending in the
door's defect, which the walk reads as `Torn` for the other
stored-contradiction arms (`ImageMismatch`, `WindingMismatch`). Decide
which one it is.

## `of_offset`'s lever arms, measured (PR 6474)

PR 6474 left `of_offset`'s `_ => NoOffsetBound` as it was. Two of the
arms it folds carry their own lever at the pcurve door, and through the
fold both end "not yet". Measured at rest on a cone, from
`AnalyticRung3Refusal::of_offset(Cone, e).render(Reading::AtRest)`:

- `e = PcurveCertifyError::PlaceholderChart` (pcurve door:
  `PLACEHOLDER_RECOURSE`) and
- `e = PcurveCertifyError::CarrierDomain(..)` (pcurve door:
  `CARRIER_DOMAIN_RECOURSE`)

both read: "the carrier's distance from the cone has no certified bound:
the operand's canonical implicit form composed along the carrier has no
certified bound. There is no way through yet". The rung-3 offset read
(`pcurve_cache::projected::offset_rounds`) takes analytic operands, so
neither arm is shown to reach it; that is not proved, which is why the
fold is recorded here rather than made `unreachable!`.

## Merged from `describe-maps-every-chart-pcurve-escalation-to-chart-image` and `chart-image-unavailable-folds-uncovered-and-off-chart`

`mint_refusal` (`crates/geom-brep/src/certify.rs`) folds escalations too.
`ChartClass` and `GeneralLane` keep their own check, and an incidence
refusal is lifted out whole with its `why` and margin. Every other
`Escalated { check, .. }` becomes `CertCheck::ChartImage`, which ends in
the defect ending, so an azimuth or tube headroom in band ends sized at
the pcurve door and as a defect through the edge certifier. Carry the
`PcurveCheck` through, or nest the refusal.
