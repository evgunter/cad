---
id: lily-wall-8-at-1e-12-escalates-its-minted-section-edge-on-the-plane-nurbs-hull-value
kind: issue
title: "lily wall 8 at ε 1e-12: past the stem section's march, a minted edge's plane × NURBS hull value escalates in band (4.96e-12 m)"
status: open
opened: 2026-12-06
priority: P0
cost: M
refs: [lily-wall-8-at-1e-12-spends-the-stem-sections-march-on-limb-2-against-the-thin-torus, curved-demo-joins-build]
---

Filed by SHELL's `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`
(branch `shell/torus-core-composite`). P0 by the band rule only:
`curved-demo-joins-build` (P0) parks on it.

## Measured

With the torus composite conditioned (limb 2 against the thin stem
torus, R 5, r 0.06, now reads at about its carrier's own width), the
tour's lily wall 8 at ε 1e-12 (`demos/tour/src/lily.rs`, the long leaf
unioned into the stem) no longer spends the torus × spline section's
march on limb 2: the section builds, and the join refuses later, at a
minted edge's certificate:

`Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Escalated { check: PlaneNurbsHullValue, sample: 4294967295, cause: Indeterminate { margin: Value(4.9599574704491596e-12), terminal_sliver: false, band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("ssi_hull_value_chart") } } })))`

A measured value of 4.96e-12 m in the band's gap, at the edge's
at-rest certificate against a NURBS face. Which edge (the stem section's
minted spline carrier against the leaf wall, or another) is not read
here: the refusal hands back no view of the join's working body. The
teapot's wall 3 stops at the same check at 1e-12 (1.01e-12 m,
`sectarms/a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`);
whether the cause is shared is not known. The probe pins this stop
(`walls::CURVED_JOIN_STOPS`).
