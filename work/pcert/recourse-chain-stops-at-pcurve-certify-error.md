---
id: recourse-chain-stops-at-pcurve-certify-error
kind: issue
title: PcurveCertifyError's stopping arms are per-SITE, not per-arm: the recourse chain's last second-hop carrier, cut from the second-hop unit
status: closed
opened: 2026-09-21
closed: 2026-12-24
cost: H
priority: P3
---


(FIX implementer, the second-hop unit) Cut by carrier from
`recourse-chain-stops-at-the-second-hop-carriers`, whose other four
carriers landed together. The method is that row's and the parent's:
per carrier, give the arms a repair **grounded in the module's or the
variant's own docs**, add `every_<carrier>_arm_names_a_recourse`, prove
it red by mutation, and assert a delegating arm TRANSITIVELY only where
the carrier below has an enforcement row of its own.

## The re-derived reading (at 161e610)

`PcurveCertifyError` (`crates/geom-brep/src/pcurve_cache.rs`) is
**fifteen variants**, as the parent row counted. Three delegate
soundly: `FittedEscalated` and `Escalated` carry
`COINCIDENCE_RECOURSE`, `Band` carries `BandError`, which has its own
row. `ChartRow` delegates to `SplineError`, which HAS a row as of this
unit — that arm is now transitively sound and wants only the assertion.
(Disputed, 2026-09-28: the two escalation arms' menu is unlabelled and
offers a declaration the boundary's own fit has no object for — see
`pcurve-certify-escalation-renders-the-coincidence-menu-unlabelled`.)
Three arms already name a repair and rewriting them would be a loss
(a fourth, `FittedMateMissing`, was deleted on
`pcert/fitted-row-reads-carrier-and-chart`):
`FittedLaneUnsupported` (three scalars to replay at),
`AzimuthPeriodExceeded` (split the edge first), and — by a reading, not
by the verb match —
`UnsupportedChart`, which routes the caller to the fitted lane.

**Seven arms stop at the condition**: `UnsupportedCarrier`,
`IsoUnsupported`, `FittedCertificate`, `IntervalNotForward`,
`ChartWindingUnsupported`, `ResidualExceeded`, `TrimEscape`.

## Why it is its own unit — the shape is not the others'

Two of the seven do not render prose of their own at all. Their whole
content is a `&'static str` payload minted at the refusal SITE:

- `IsoUnsupported { what }` renders `"the iso-line lane refuses this
  class — {what}"`, and `what` is one of **fourteen distinct literals**
  minted across `pcurve_cache.rs` (the iso lane) and `topo::pcurves`.
  Each names a different excluded class — an mvfs placeholder chart, a
  LINE seam on a rational column, an iso line leaving the chart domain,
  a seam carrier whose spline structure is not the traversed column's,
  and so on. A repair belongs at each site; a single clause at the arm
  would be exactly the blanket tail PR 2354 removed, and would read as
  a complete chain while proving nothing about any of the fourteen.
- `FittedCertificate { limb, what, magnitude }` is the same shape over
  the SSI certificate's own refusals, flattened to three parts at
  translation time.

So this carrier's unit is a per-SITE pass over two other modules'
refusal vocabularies, plus five ordinary arms — a different job from
the four that landed, and one that wants a real read of the SSI and
iso-lane domains before a repair is written. Writing one without that
read is how a wrong repair ships in confident prose.

## Fence

`crates/geom-brep/src/pcurve_cache.rs` is **CHART's**; the iso `what`
literals are also minted in `crates/topo/src/pcurves.rs` (**TRIM's**).

## What pins these messages today

Nothing discriminates any of the fifteen renderings; the enforcement
row this carrier is owed is also the first pin it will have had. The
missing pin is part of the defect, not a baseline to preserve.

## When this lands

`every_pcurve_mint_error_arm_names_a_recourse`
(`crates/topo/src/pcurves.rs`) asserts its `Certify` arm as a
DELEGATION only, which is honest exactly while this row is open. It
becomes transitive — and the chain from `ValidationError::Pcurve` is
proved end to end — in the PR that closes this.

## Re-homed to PCERT, 2026-09-21

(FIX orchestrator) Filed on FIX's slate by the lane that cut it, which
read `crates/geom-brep/src/pcurve_cache.rs` as CHART's at its own merge
base. **`scripts/work.py territory` says `pcert`** — this program opened
while that lane was running. Routing from the instrument rather than
from a report, which is the correction this dispatching seat has now
made eight times.

It leaves FIX because FIX takes only rows whose fix is already written,
and this row says plainly that its own is not: the repairs belong at
fourteen distinct `&'static str` minting sites across two crates, and
writing them needs a real read of the SSI and iso-lane domains —
*"writing one without that read is how a wrong repair ships in confident
prose."*

It lands on PCERT because this is the certifier's own refusal
vocabulary, and your slate already carries
`pcurve-fit-refusal-drops-the-domain-doors-reason` — the same class on
the same family.

**One thing became true while this row was being written**, and it
shortens the job: `SplineError` now carries
`every_spline_error_arm_names_a_recourse`, so `PcurveCertifyError::ChartRow`
is transitively sound and wants only the assertion, not a repair.

The second fence is `crates/topo/src/pcurves.rs` (**TRIM's**), where the
iso lane's `what` literals are also minted.

## Evidence: `IntervalNotForward` conflates two verdicts (ENCL, 2026-09-28)

`PcurveCertifyError::IntervalNotForward` is raised on
`decide("pcurve_interval_forward", …) == Sign::Zero | Sign::Negative`
at four sites in `pcurve_cache.rs` (~:2605, ~:3364, ~:3543, ~:3905),
so its repair is two arms, not one: a Zero span is band-decided (a
lever, and the conditional tolerance), a Negative one sign-certain.
`certify`'s own `CertifyError::IntervalNotForward` now carries that
verdict (`recourse::Definite`) and routes each through
`certify::recourse`; the pcurve arm can follow the same shape.

The SSI tube's refusal now carries its verdict
(`SsiError::TubeStraddles { verdict: recourse::Refused, .. }`), and
`ssi_refusal` in `pcurve_cache.rs` flattens it back to a bare `f64`
(`FittedMagnitude::CertifiedClearance { certified_clearance:
verdict.margin(), .. }`): a fresh copy of the same Zero/Negative
conflation on this carrier.


## D36 (2026-10-01, `pcert/d36-unsupported-carrier-split`)

`UnsupportedCarrier` is no longer one of the stopping arms: D36 split it
into `UnsupportedCarrier { chart, carrier, class }`, `CarrierOffChart
{ chart, carrier, why }` and `ImageMismatch { image, why }`, each of
whose `Display` names its pair and ends in a `Recourse:` clause, pinned
by `pcurve_cache::tests::every_carrier_refusal_arm_names_its_pair_and_a_recourse`.
The other six stand, and the variant count is nineteen.

## Evidence: the conflation now keeps the image's span off the edge's decision (ENCL, 2026-10-19)

`encl/param-span-doors` makes the edge certifier's `CertCheck::ParamSpan`
and `CertCheck::ParamWinding` `RefusedSide::Unminted`, so a reading
certainly on their refused side panics at a build
(`SizedDecision::recourse`, `crates/geom-brep/src/recourse.rs`). The
image checks could not keep routing there: `PcurveCertifyError::IntervalNotForward`
still folds a `Sign::Zero` verdict into a sign-certain refusal (the
`pcurve_interval_forward` sites in `crates/geom-brep/src/pcurve_cache.rs`
and `pcurve_cache/projected.rs`), so a positive span in band, which an
operation at a looser tolerance reaches on an edge minted at a tighter
one, would read as certainly refused and panic. `PcurveCheck`'s routing
now reads `ParamSpan` as the forward decision on the image
(`SpanDecision::Forward`, as `CertCheck::ImageSpan` does) and
`AzimuthPeriod` / `TubePeriod` as the winding decision on it
(`SpanDecision::Winding`), both `RefusedSide::StoredContradiction` in
the edge's levers (`PcurveCheck::routing`). Once the image's span
verdict carries its `Refused` margin, its span check can return to the
edge's decision; the period gates stay apart, since a spline image can
sweep past a period from input no door refuses.

Note (PR 5393, 2026-10-19): rendering an `Unminted` refusal at a build no longer panics in geom-brep. The kernel-bug panic exists only at topo's `policy_lane::kernels_own`. Earlier notes here that cite the build panic in `SizedDecision::recourse` describe the state before this PR. (ENCL orchestrator)

Note (PR 5401, 2026-10-19): `policy_lane::kernels_own` is gone. The kernel-bug panic now lives in `policy_lane::Origin::read`: every topo edge certification passes an `Origin`, and `Origin::Kernels(site)` panics on a span refusal. (ENCL implementer)

- 2026-11-02 — moved from PCTAIL to PCERT by `git mv` when PCTAIL merged into PCERT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and PCTAIL had fallen far under it).

## Closed (2026-12-24, tracker clean-up): fixed

`PcurveCertifyError::decided` (`crates/geom-brep/src/pcurve_cache.rs`) is an
exhaustive match that gives every arm a decision, and `render(at)` ends
each refusal by it. `Display` is the payload alone. The per-site `what`
strings no longer have to carry a recourse: `IsoUnsupported` ends "not
yet".
