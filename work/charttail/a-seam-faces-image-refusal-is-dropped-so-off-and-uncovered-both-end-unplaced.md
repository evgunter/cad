---
id: a-seam-faces-image-refusal-is-dropped-so-off-and-uncovered-both-end-unplaced
kind: issue
title: A seam face's image refusal is dropped, so off and uncovered both end Unplaced
status: open
opened: 2026-11-04
priority: P2
cost: M
---


Filed by `pcert/spline-chart-incidence` (the §5 sweep). `topo/src/pcurves.rs`
`seam_face` reads `pcurve_of(body, half_edge, band).ok()?`, and its callers
(`boolean/ops.rs`'s `DescribeRefusal::failed`, `splitting/finish.rs`'s
`SplitFinishError::Undescribed`) map the `None` to `EdgeDescribeFailure::Unplaced`.
Since `pcert/spline-chart-incidence`, `pcurve_of` on a spline wall ends a carrier
shown off the wall `CarrierOffChart` and one read in band `Escalated
(ChartIncidence)`; the `.ok()?` drops both, so off, in band and uncovered all end
`Unplaced`. Carry the mint's refusal to the caller's ending instead.

## Vetted (2026-12-09), re-priced M

This still holds on `origin/main` at f1ad5e4675.
`crates/topo/src/pcurves/mint.rs` `seam_face` reads
`pcurve_of(body, half_edge, band).ok()?`. Its two callers still map the
`None` to `EdgeDescribeFailure::Unplaced`:
- `boolean/ops.rs`, the `describe_edges` seam arm, through
  `DescribeRefusal::failed`;
- `splitting/finish.rs`, through `SplitFinishError::Undescribed`.

The row's names have drifted. `CarrierOffChart` no longer exists: an
off-chart carrier is now a `PcurveCertifyError::Incidence` refusal,
classified through `IncidenceRead::is_definite`.

This is not a chore. Carrying the refusal means sorting every
`PcurveMintError` arm into an ending of each caller's vocabulary.
`boolean/ops.rs` `walk_refusal` / `walk_certify_refusal` is the model of
such a sort, over about 30 arms. The sort has three parts:
- definite-off goes to a `Failed { Chart }` arm, or to a new failure;
- read-in-band goes to `DescribeRefusal::Undecided`, whose escalation is
  a `MustCarryEscalation` the mint's refusal does not carry yet;
- the split's `SplitFinishError` holds no undecided arm beside
  `Undescribed`.

Re-priced `C` → `M`.
