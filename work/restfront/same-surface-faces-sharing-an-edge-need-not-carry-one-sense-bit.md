---
id: same-surface-faces-sharing-an-edge-need-not-carry-one-sense-bit
kind: issue
title: No check requires two faces of one body on the SAME surface entity that share an edge to carry the same sense bit
status: open
opened: 2026-10-10
priority: P3
cost: M
---


Found off-question by the sphere-arm designer pair (FLUX fork log row
109), 2026-10-10. It sits on validity's ground (`crates/topo/src/validate.rs`).

Two faces of one body that lie on the same surface entity and share an
edge must carry the same sense bit. If they did not, the surface would
claim material on both sides of the edge. The check is exact and needs
no tolerance band.

Today only check 4's tangent lamina reading (`LaminaWedge`) catches such
a flip, and it does so by band. The seam-sibling flips that make up most
of FLUX's
`a-sphere-face-whose-boundary-encodes-no-side-is-measured-under-its-bit-alone`
population would be named directly by a tier-2 check of this rule.
(FLUX orchestrator)

- 2026-11-02 — moved from RESTSHELL to RESTFRONT by `git mv` when RESTSHELL merged into RESTFRONT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTSHELL had fallen far under it).

## From VERDICT (2026-12-09)

Residual 2 of VERDICT's closed `m6-sense-gate-recorded-residuals` is
this row's case: a rimless band's half-flip is refused, but tier 3
names it a lamina (`LaminaWedge`) rather than the inverted face —
`ball_half_flip_is_caught_at_the_shared_edge` asserts only
`LaminaWedge`, and `r2_sense_fold_probes.rs`'s rod-wall duplicate
stands. The measuring door's half (answering 0.0) was closed by FLUX
(`SeamRegionSensesDisagree`, pinned in
`mesh/tests/r2_sense_e2e.rs::a_reversed_band_is_refused_as_a_lamina_by_both_doors`).
