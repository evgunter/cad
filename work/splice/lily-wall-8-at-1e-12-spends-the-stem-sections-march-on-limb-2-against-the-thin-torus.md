---
id: lily-wall-8-at-1e-12-spends-the-stem-sections-march-on-limb-2-against-the-thin-torus
kind: issue
title: lily wall 8 at ε 1e-12: the torus × spline section's march spends its budget with the fitted carrier's limb 2 in band against the thin stem torus
status: closed
closed: 2026-12-06
pr: 8520
opened: 2026-12-01
priority: P0
blocked_on: [the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding]
---

Filed by `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` (2026-11-30). P0 by the band rule only: `curved-demo-joins-build` (P0) parks on it.

## Measured

At ε 1e-12 the tour's lily now builds its lower stem, whose torus (R 5, r 0.06) certified only through the within-band reader's closed forms. So the lily's wall probes run at that row for the first time. Wall 8 (`demos/tour/src/lily.rs`, the long leaf unioned into the stem) refuses:

`GermSectionUnbuilt { a_kind: Torus, b_kind: Nurbs, why: Refused(Unaccounted { cause: "ssi: refined over 3 rounds to 17145 samples, then the 20000-step budget stopped it: whether the fitted carrier passes limb 2 (control-hull sup-norm bound) is undecided: margin 1.6101012332283827e-12 lies inside the ambiguity band (1e-12, 1e-11)" }) }`

The fitted spline carrier's limb 2 against the thin torus reads through the torus composite, whose conditioning is SHELL's `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`. That fix is the expected way out; this row closes when the wall moves past it at 1e-12. The probe pins the stop (`walls::CURVED_JOIN_STOPS`).

## Closed (SPLICE, PR 8520, 2026-12-06)

The torus composite is posed about the tube's core (`the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`), and lily wall 8 at ε 1e-12 moves past this stop. Measured with `CAD_TOLERANCE_EPS=1e-12`, `lily::wall_probes::<f64>`. The torus × spline section now marches, and the join stops on the minted edge's at-rest certificate: `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Escalated { check: PlaneNurbsHullValue, margin 4.96e-12, predicate ssi_hull_value_chart } })))`. That is SECTARMS' P0 `a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`, which also holds teapot wall 3. The probe and `walls::CURVED_JOIN_STOPS` are re-pinned there. Its next stop was not chased.
