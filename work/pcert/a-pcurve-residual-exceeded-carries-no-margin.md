---
id: a-pcurve-residual-exceeded-carries-no-margin
kind: issue
title: PcurveCertifyError::ResidualExceeded carries no margin, where CertifyError::ResidualExceeded carries a MarginDiag, so no reader can size a pcurve's definite miss
status: open
opened: 2026-12-12
priority: P3
cost: E
refs: [9052]
---


`geom_brep::pcurve_cache::PcurveCertifyError::ResidualExceeded`
(`crates/geom-brep/src/pcurve_cache.rs` ~:2720) is `{ check, sample }`.
Its curve-side sibling `geom_brep::certify::CertifyError::ResidualExceeded`
(`crates/geom-brep/src/certify.rs` ~:633) also carries
`margin: MarginDiag`, "what the classifier saw of the miss, for error
reporting only", and its `Escalated` sibling carries the classifier's
`cause`. So a pcurve's definite miss is the one certify refusal whose size
no reader can see.

Met by WALKS's PR 9052: `split_seam_vanishing_tilt.rs`'s
`carrier_resolution` admits a check-8 finding on the seam ellipse only
within a few ulps of the ellipse's own rounding. It can bound an
`Escalated` finding by `cause.margin`, but it can bound a
`ResidualExceeded` one only through the pose (ψ and ε), so at 1e-12 a
large residual on an ellipse row at small ψ would still be admitted. The
test says so at its site.

**What would close it.** `ResidualExceeded` carries the classifier's
`MarginDiag` as `CertifyError`'s does (or the two share one shape), and
`carrier_resolution` bounds it like `Escalated`.

(filed by the WALKS orchestrator, sitting in, 2026-12-12)

## Clean-up (2026-12-24)

`IntervalNotForward` is the same gap: `CertifyError`'s carries its verdict,
and `PcurveCertifyError`'s is a unit variant that decides
`SignCertain(None)`, so a zero span and a backward one read alike. Carried
here from `recourse-chain-stops-at-pcurve-certify-error`, closed today.
