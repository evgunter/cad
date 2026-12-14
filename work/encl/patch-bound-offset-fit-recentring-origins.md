---
id: patch-bound-offset-fit-recentring-origins
kind: issue
title: patch_bound and offset_fit recentre the same homogeneous nets against different origins — unifying the two centres needs a measurement
status: closed
opened: 2026-09-01
refs: [1403, 1006]
priority: P1
cost: M
closed: 2026-12-14
pr: 9253
branch: encl/recentring-frame
---

## From GitHub issue 1532

Opened 2026-09-01; 0 comments.

(S-CERT orchestrator) Found by CERT-10's second reviewer (PR 1403): `patch_bound::comp_nets`' doc had assigned "unifying the two centres" to "issue 1006, CERT-10, which owns this seam" — i.e. to the unit that chose to keep the seam, a residue with no owner. The doc now names this issue instead. The lane's own statement of the residue:

CERT-10 (issue 1006) unified the two channel extractions' STORAGE — both build a `geom_core::spline::net::TensorNet`, and the flat/nested bridge is deleted. What it deliberately did NOT unify is the recentring origin. `patch_bound::comp_nets` extracts `w·P` and recentres LATER and per cell, off the cell's own control window (`window_tilde_hull`), because a cell-local hull is what it reads. `offset_fit::channel` extracts `w·(P − c)` against a WHOLE-PATCH origin, because its net feeds polynomial products formed once over the merged break structure, where the ring's rounding scales with the coordinate. Both are correct for their consumer; they are different centres because they are read at different granularities.

Unifying them means deciding whether the composite lane can afford a per-cell centre (it re-forms its products per cell, so the answer is a cost measurement on `offset_fit`'s own numbers) or whether the cell lane must give up its tighter one (it would widen every offset certificate, which is measurable against the micron row). Either way it is a measured decision, not a refactor, and CERT-10 was the wrong unit to make it. Filed so it has an owner. S-CERT-adjacent ground (`geom-brep`); the seam is cross-referenced from both sites; the storage-shape sibling (`spline::compose`'s transpose bookkeeping) is recorded in CERT-10's sweep table as Track R/C consolidation ground. No live claimant.

## Home

`work/cert/` — both sites, `crates/geom-brep/src/patch_bound.rs` and `crates/geom-brep/src/offset_fit.rs`, are named territory globs of S-CERT, and it is CERT-10's own residue.

## Re-homed (2026-09-06)

Moved from `work/cert/` to `work/props/` on S-CERT's exit walk PR
(#1924, its handoffs ledger; merged by Ev 2026-09-06 = ratified), before
`work/cert/` was deleted at sweep 7 of `docs/DOC-LEDGER.md`. Id, body
and header are unchanged; the directory is the claim (`work/README.md`).
The `## Home` section above naming `work/cert/` is superseded by this
line and is kept as the record of why the file was filed there.

## Un-parked (band-rule triage, 2026-10-25)

Parked 2026-09-26 on `f64-refinement-inside-an-enclosure-has-five-more-sites` because the lerp-form width in the Bézier decomposition swamped any per-cell centre, so the measurement had to wait ("Measure after", `work/encl/log.md`). That was the row's site 5, and PR 3524 closed it. The one site still open there, `crates/mesh/src/chords.rs`, is not on either recentring path, so the measurement can be taken now. Re-priced from the legacy `cost: D`: `M`, with `design: true` for the open choice between the two centres.

## The home (JETFRAME, CLEAR, 2026-11-01)

JETFRAME gave `geom` a per-cell centre of its own: `rect_jet` and
`span_deriv` read each cell's homogeneous net about the evaluation at
that cell's middle (`net::cell_origin`). That is the cell-local choice
this row weighs, made where the consumer is per cell. It does not
decide this row: `patch_bound::comp_nets` already reads per cell, and
`offset_fit::channel`'s whole-patch origin feeds products formed once
over the merged break structure, so the cost measurement on
`offset_fit` this row asks for is still owed.

## Measured (2026-12-14)

The measurement is taken on both halves. The prototype was a local, uncommitted change to `offset_fit`, `patch_bound` and two `geom-core` helpers. A probe crate outside the workspace drove it, and the change was reverted before this commit. This section reports numbers and the reasons behind them. It does not choose between the centres.

### What the tree does today (premise check)

The row's description of `patch_bound` is older than the code. `window_tilde_hull` was deleted in `dde53d99c2` ("patch_bound rational_cells reads the second-order quotient pieces"). Today the two consumers read a frame as follows:

- **`patch_bound`, rational arm (`rational_cells`).** It passes `origin: points[0]` to `cell_second_quotients`: the first active control point of each knot **span**'s window, as an exact point. All `splits` pieces of that span share the one frame. So "per cell" here means per span, and on a single-span base it means one frame for the whole patch.
- **`patch_bound`, integral arm.** The derivative nets are differences and read no frame. Only `integral_area_floor` reads one: `polynomial_area_pieces` subtracts `points.first()`, the refined window's first point. On the refined arm that point is an interval enclosure, not a point.
- **What reaches an offset certificate from `patch_bound`.** Only what `meter_patch` hands over: `PatchRegularity::floor`, the divisor of τ in `Composite::cell_terms`, plus the speeds and the collapse reach.
- **`offset_fit` (`recentre_origin`, `channel`).** It uses the bbox midpoint of the base's control net and subtracts it in the ring.
- **The products are already per cell.** `PatchSpans::mul`, `add` and `sub` form each cell's Bernstein product separately, and no product is shared across cells. A per-cell centre therefore does not force the products to be re-formed. It forces one of two things:
  - **per-cell shift:** translate each cell's decomposed coefficients by `(c_k − c₀)·w` in the ring;
  - **per-cell rebuild:** decompose each cell against its own `c_k`, so that `P − c_k` is rounded once, at the cell's scale.

### How it was measured

**Variants.** Each variant is one switch in the prototype.

- **`offset_fit`:**
  - whole bbox midpoint (production);
  - world zero (no recentring);
  - whole patch, first control point;
  - per-cell shift;
  - per-cell rebuild.

  For both per-cell variants, `c_k` is the base evaluated at the merged cell's parameter middle. That is JETFRAME's `net::cell_origin` reading.
- **`patch_bound`:**
  - production;
  - whole-patch bbox midpoint;
  - base evaluated at the span's (refined span's) middle, the JETFRAME reading;
  - production's own location (first point) taken as an `f64` point;
  - world zero.

**Fixtures.**

- geom-brep's `bowed()` (`tests/approx_surface.rs`) at d = ±0.05.
- The twisted loft's saddle wall, `nurbs_walls(&twisted_loft(0.3))[0]` from `crates/sweep/tests/common/approx.rs`, rebuilt in the probe. Production reproduces its pinned `3.8445e-10` on 49×26 at round 9, so the rebuilt wall is the same wall.
- The micron row's rational quarter cylinder at d = 1e-6 (see (B)).
- Two multi-span controls, added because every named fixture is a single-span base:
  - `bowed4`: `bowed` with u and v refined at 0.5;
  - `qcyl4`: the quarter cylinder refined in u at 0.25, 0.5 and 0.75.

Each fixture was also run translated by (s, s, s) for s = 1e3 and s = 1e6.

**Two readings per case.**

1. **Fixed fit.** Production's fit at that ε, or, where that ε refuses, at the coarsest of 1e-9, 1e-8, 1e-6 and 1e-3 that certifies. It is certified under every variant with `certify_offset_at`. This isolates the certificate's width, because the fit and the grid are held fixed.
2. **The whole loop.** `fit_offset_at` under every variant, giving rounds, grid, bound and time. A tighter cell bound can move the marking, so loop numbers mix width with schedule.

**Containment.** Every fit was sampled on a 61×61 grid against `offset_point` of the untranslated base. For translated fits, the fit was first moved back by −s, which is exact by Sterbenz and asserted per coordinate. Every certified loop row and every fixed-fit certificate under every variant contained its sample: 0 failures. A refused loop row returns no fit, so it has nothing to sample.

**Timing.**

- Release build with `debug-assertions = true`, as the workspace's release profile has.
- Each time is the best of 3, or 1 run when a run took over 20 s.
- The box has 4 cores, shared with other lanes. Over the 217 three-run measurements, the spread between the 3 runs was a median of 4%, a p90 of 13.5% and a maximum of 36%. Read time ratios inside about ±10% as no difference.

### (A) `offset_fit` with a per-cell centre

**A1 — fixed fit: the certificate's width alone.** Each variant column is `hull_sup` relative to production, minus one. A negative value is tighter.

| fixture | shift | d | fit ε | sampled max | `hull_sup`, whole (prod) | world zero | whole, first control point | per-cell shift | per-cell rebuild | shift time | rebuild time |
|---|---|---|---|---|---|---|---|---|---|---|---|
| bowed | 0 | 5e-2 | 1e-9 | 3.681e-10 | 9.249730e-10 | -2.0e-07 | -2.0e-07 | -5.2e-08 | -3.1e-07 | ×1.02 | ×9.4 |
| bowed | 0 | -5e-2 | 1e-9 | 3.681e-10 | 9.249731e-10 | +8.7e-08 | +8.7e-08 | -1.4e-07 | -2.1e-07 | ×1.03 | ×9.8 |
| bowed | 1e3 | 5e-2 | 1e-9 | 3.682e-10 | 9.251251e-10 | +1.2e-03 | -2.7e-07 | -2.2e-07 | -2.5e-07 | ×1.07 | ×9.8 |
| bowed | 1e3 | -5e-2 | 1e-9 | 3.684e-10 | 9.253989e-10 | +1.0e-03 | +1.1e-07 | -1.9e-07 | -2.0e-07 | ×1.00 | ×9.1 |
| bowed | 1e6 | 5e-2 | 1e-8 | 9.827e-10 | 1.939327e-09 | +1.4e+00 | +1.5e-07 | -7.5e-08 | -1.4e-07 | ×0.95 | ×8.5 |
| bowed | 1e6 | -5e-2 | 1e-8 | 1.311e-09 | 2.697975e-09 | +7.4e-01 | +1.3e-07 | -5.9e-08 | -9.1e-08 | ×1.01 | ×9.0 |
| bowed4 | 0 | 5e-2 | 1e-9 | 3.681e-10 | 9.249711e-10 | -3.1e-07 | -3.1e-07 | -1.9e-07 | -3.4e-07 | ×1.02 | ×5.5 |
| bowed4 | 0 | -5e-2 | 1e-9 | 3.681e-10 | 9.249715e-10 | +8.5e-08 | +8.5e-08 | -1.3e-07 | -2.0e-07 | ×1.08 | ×5.9 |
| bowed4 | 1e3 | 5e-2 | 1e-9 | 3.682e-10 | 9.252541e-10 | +1.2e-03 | -2.5e-07 | -2.3e-07 | -2.4e-07 | ×1.04 | ×5.4 |
| bowed4 | 1e3 | -5e-2 | 1e-9 | 3.683e-10 | 9.255323e-10 | +1.0e-03 | +1.1e-07 | -1.8e-07 | -1.9e-07 | ×0.98 | ×5.2 |
| bowed4 | 1e6 | 5e-2 | 1e-8 | 1.184e-09 | 2.327936e-09 | +1.0e+00 | +3.2e-07 | -9.3e-08 | -1.4e-07 | ×1.01 | ×5.2 |
| bowed4 | 1e6 | -5e-2 | 1e-8 | 1.039e-09 | 2.107806e-09 | +1.1e+00 | +1.6e-07 | -9.9e-08 | -1.8e-07 | ×0.98 | ×5.0 |
| saddle | 0 | 5e-2 | 1e-9 | 1.943e-10 | 3.844453e-10 | +3.1e-06 | +3.1e-06 | -1.2e-06 | -1.7e-06 | ×0.96 | ×154.2 |
| saddle | 0 | -5e-2 | 1e-9 | 1.943e-10 | 3.844453e-10 | +3.3e-06 | +3.3e-06 | -1.1e-06 | -1.3e-06 | ×0.98 | ×159.2 |
| saddle | 1e3 | 5e-2 | 1e-9 | 1.943e-10 | 3.843324e-10 | +9.2e-03 | +3.4e-06 | -1.2e-06 | -1.8e-06 | ×0.99 | ×149.5 |
| saddle | 1e3 | -5e-2 | 1e-9 | 1.944e-10 | 3.847438e-10 | +9.3e-03 | +3.0e-06 | -1.0e-06 | -1.6e-06 | ×1.01 | ×157.3 |
| saddle | 1e6 | 5e-2 | 1e-8 | 2.022e-09 | 4.315604e-09 | +8.1e-01 | -1.2e-09 | -8.1e-08 | -1.5e-07 | ×1.03 | ×52.0 |
| saddle | 1e6 | -5e-2 | 1e-8 | 2.001e-09 | 4.369939e-09 | +7.7e-01 | +6.8e-08 | -5.3e-08 | -8.4e-08 | ×1.08 | ×57.8 |
| qcyl-micron | 0 | 1e-6 | 1e-3 | 1.368e-06 | 1.230768e-05 | -8.1e-11 | +2.1e-09 | -1.6e-09 | -2.2e-09 | ×1.04 | ×16.3 |
| qcyl-micron | 0 | 1e-6 | 1e-6 | 1.649e-07 | 3.449310e-07 | +3.2e-09 | +1.3e-08 | -7.0e-09 | -1.1e-08 | ×1.01 | ×19.0 |
| qcyl-micron | 1e3 | 1e-6 | 1e-3 | 1.368e-06 | 1.230769e-05 | +4.7e-06 | -1.9e-09 | -1.4e-09 | -1.9e-09 | ×1.01 | ×16.2 |
| qcyl-micron | 1e3 | 1e-6 | 1e-6 | 1.649e-07 | 3.449317e-07 | +2.7e-05 | -5.7e-09 | -3.9e-09 | -8.0e-09 | ×1.02 | ×19.6 |
| qcyl-micron | 1e6 | 1e-6 | 1e-3 | 1.369e-06 | 1.231522e-05 | +4.4e-03 | -1.7e-09 | -1.2e-09 | -1.7e-09 | ×1.05 | ×16.8 |
| qcyl-micron | 1e6 | 1e-6 | 1e-6 | 1.652e-07 | 3.453143e-07 | +3.0e-02 | -5.9e-09 | -5.6e-09 | -8.7e-09 | ×1.03 | ×20.1 |
| qcyl4 | 0 | 1e-6 | 1e-3 | 1.391e-06 | 1.260987e-05 | +7.9e-11 | +2.2e-09 | -1.5e-09 | -2.1e-09 | ×1.01 | ×14.3 |
| qcyl4 | 0 | 5e-2 | 1e-6 | 2.012e-07 | 3.652139e-07 | +1.2e-08 | +1.1e-08 | -2.8e-09 | -4.2e-09 | ×0.99 | ×46.2 |
| qcyl4 | 0 | -5e-2 | 1e-6 | 4.856e-07 | 9.443967e-07 | +2.1e-09 | +4.1e-09 | -1.1e-09 | -2.0e-09 | ×0.96 | ×15.3 |
| qcyl4 | 1e3 | 1e-6 | 1e-3 | 1.391e-06 | 1.260988e-05 | +4.7e-06 | -1.7e-09 | -1.1e-09 | -1.7e-09 | ×1.01 | ×13.8 |
| qcyl4 | 1e3 | 5e-2 | 1e-6 | 2.012e-07 | 3.652145e-07 | +5.3e-05 | +9.1e-09 | -1.8e-09 | -3.4e-09 | ×1.04 | ×48.0 |
| qcyl4 | 1e3 | -5e-2 | 1e-6 | 4.856e-07 | 9.443974e-07 | +2.6e-05 | +2.7e-09 | -2.5e-10 | -1.1e-09 | ×1.04 | ×16.2 |
| qcyl4 | 1e6 | 1e-6 | 1e-3 | 1.391e-06 | 1.261753e-05 | +4.6e-03 | -1.8e-09 | -1.4e-09 | -1.9e-09 | ×1.04 | ×13.9 |
| qcyl4 | 1e6 | 5e-2 | 1e-6 | 2.015e-07 | 3.656249e-07 | +6.1e+01 | +9.1e-09 | -1.6e-09 | -3.1e-09 | ×0.92 | ×43.6 |
| qcyl4 | 1e6 | -5e-2 | 1e-6 | 4.858e-07 | 9.449029e-07 | +2.5e+01 | -7.8e-10 | -5.7e-10 | -1.5e-09 | ×1.02 | ×16.4 |

**A2 — the whole refinement loop.** Each variant column is the bound relative to production, minus one; rounds and grid are given in brackets where they differ from production's. A per-cell rebuild was not run where the naive rebuild costs O(cells²) at ε ≤ 1e-9 with about 2000 cells. The bowed 1e-12 rebuild row comes from one run of the same probe without the timers.

| fixture | shift | d | ε | whole (prod): outcome, bound | rounds, grid | time | world zero | per-cell shift | time | per-cell rebuild | time |
|---|---|---|---|---|---|---|---|---|---|---|---|
| bowed | 0 | 5e-2 | 1e-9 | certified 9.2497e-10 | 3, 11×11 | 0.06 s | -2.0e-07 | -5.2e-08 | ×1.06 | -3.1e-07 | ×7.95 |
| bowed | 0 | -5e-2 | 1e-9 | certified 9.2497e-10 | 3, 11×11 | 0.06 s | +8.7e-08 | -1.4e-07 | ×1.03 | -2.1e-07 | ×8.61 |
| bowed | 0 | 5e-2 | 1e-12 | cap 2.0705e-12 | 8, 45×45 | 2.17 s | -1.6e-04 | -9.5e-05 | ×1.01 | -3.1e-4 | ×217 |
| bowed | 0 | -5e-2 | 1e-12 | cap 2.0708e-12 | 8, 45×45 | 2.19 s | -2.3e-04 | -1.2e-04 | ×0.99 | — | — |
| bowed | 1e3 | 5e-2 | 1e-9 | certified 9.2513e-10 | 3, 11×11 | 0.06 s | +1.2e-03 | -2.2e-07 | ×1.02 | -2.5e-07 | ×7.74 |
| bowed | 1e3 | -5e-2 | 1e-9 | certified 9.2540e-10 | 3, 11×11 | 0.06 s | +1.0e-03 | -1.9e-07 | ×1.02 | -2.0e-07 | ×7.75 |
| bowed | 1e3 | 5e-2 | 1e-12 | cap 4.6004e-12 | 7, 34×34 | 1.17 s | +6.3e-01 | -4.5e-05 | ×1.03 | — | — |
| bowed | 1e3 | -5e-2 | 1e-12 | cap 4.7591e-12 | 7, 34×34 | 1.17 s | +6.6e-01 | -8.7e-06 | ×1.05 | — | — |
| bowed | 1e6 | 5e-2 | 1e-9 | cap 1.5057e-09 | 5, 28×29 | 0.57 s | +2.2e+00 (5, 37×41) | -8.3e-08 | ×1.01 | -1.9e-07 | ×86.65 |
| bowed | 1e6 | -5e-2 | 1e-9 | stalled 3.4052e-09 | 6, 30×39 | 0.90 s | +4.0e-01 (5, 37×41) | -6.6e-08 | ×1.02 | -1.6e-07 | ×127.03 |
| bowed | 1e6 | 5e-2 | 1e-12 | cap 1.5057e-09 | 5, 28×29 | 0.56 s | +2.2e+00 (5, 37×41) | -8.3e-08 | ×1.04 | — | — |
| bowed | 1e6 | -5e-2 | 1e-12 | stalled 3.4052e-09 | 6, 30×39 | 0.95 s | +4.0e-01 (5, 37×41) | -6.6e-08 | ×1.11 | — | — |
| bowed4 | 0 | 5e-2 | 1e-9 | certified 9.2497e-10 | 1, 11×11 | 0.11 s | -3.1e-07 | -1.9e-07 | ×0.98 | -3.4e-07 | ×5.23 |
| bowed4 | 0 | -5e-2 | 1e-9 | certified 9.2497e-10 | 1, 11×11 | 0.11 s | +8.5e-08 | -1.3e-07 | ×0.96 | -2.0e-07 | ×5.12 |
| bowed4 | 1e3 | 5e-2 | 1e-9 | certified 9.2525e-10 | 1, 11×11 | 0.10 s | +1.2e-03 | -2.3e-07 | ×1.05 | -2.4e-07 | ×5.16 |
| bowed4 | 1e3 | -5e-2 | 1e-9 | certified 9.2553e-10 | 1, 11×11 | 0.11 s | +1.0e-03 | -1.8e-07 | ×0.94 | -1.9e-07 | ×4.81 |
| bowed4 | 1e6 | 5e-2 | 1e-9 | cap 1.7070e-09 | 3, 28×30 | 0.60 s | +1.9e+00 (3, 37×41) | -2.0e-07 | ×1.02 | -2.2e-07 | ×82.59 |
| bowed4 | 1e6 | -5e-2 | 1e-9 | cap 1.9307e-09 | 3, 31×33 | 0.70 s | +1.4e+00 (3, 37×41) | -2.2e-07 | ×1.02 | -2.6e-07 | ×110.48 |
| saddle | 0 | 5e-2 | 1e-9 | certified 3.8445e-10 | 9, 49×26 | 1.72 s | +3.1e-06 | -1.2e-06 | ×1.00 | -1.7e-06 | ×110.83 |
| saddle | 0 | -5e-2 | 1e-9 | certified 3.8445e-10 | 9, 49×26 | 1.72 s | +3.3e-06 | -1.1e-06 | ×1.01 | -1.3e-06 | ×115.53 |
| saddle | 0 | 5e-2 | 1e-12 | cap 1.3935e-10 | 10, 62×35 | 2.95 s | +6.4e-06 | -3.1e-06 | ×1.03 | — | — |
| saddle | 0 | -5e-2 | 1e-12 | cap 1.3935e-10 | 10, 62×35 | 2.94 s | +7.3e-06 | -2.6e-06 | ×1.12 | — | — |
| saddle | 1e3 | 5e-2 | 1e-9 | certified 3.8433e-10 | 9, 49×26 | 1.85 s | +9.2e-03 | -1.2e-06 | ×1.00 | -1.8e-06 | ×113.19 |
| saddle | 1e3 | -5e-2 | 1e-9 | certified 3.8474e-10 | 9, 49×26 | 1.98 s | +9.3e-03 | -1.0e-06 | ×1.02 | -1.6e-06 | ×109.85 |
| saddle | 1e3 | 5e-2 | 1e-12 | cap 1.3934e-10 | 10, 62×35 | 2.85 s | +2.5e-02 | -2.9e-06 | ×1.04 | — | — |
| saddle | 1e3 | -5e-2 | 1e-12 | cap 1.3910e-10 | 10, 62×35 | 3.00 s | +2.3e-02 | -2.6e-06 | ×1.02 | — | — |
| saddle | 1e6 | 5e-2 | 1e-9 | cap 1.3477e-09 | 8, 56×35 | 1.77 s | +3.0e+00 (7, 51×33) | -1.5e-07 | ×1.01 | -3.3e-07 | ×174.48 |
| saddle | 1e6 | -5e-2 | 1e-9 | cap 1.3779e-09 | 8, 51×34 | 1.56 s | +2.7e+00 (7, 51×33) | -4.3e-07 | ×1.04 | -8.7e-07 | ×152.61 |
| saddle | 1e6 | 5e-2 | 1e-12 | cap 1.3477e-09 | 8, 56×35 | 1.75 s | +3.0e+00 (7, 51×33) | -1.5e-07 | ×1.01 | — | — |
| saddle | 1e6 | -5e-2 | 1e-12 | cap 1.3779e-09 | 8, 51×34 | 1.55 s | +2.7e+00 (7, 51×33) | -4.3e-07 | ×1.05 | — | — |
| qcyl-micron | 0 | 1e-6 | 1e-3 | certified 1.2308e-05 | 4, 25×17 | 0.73 s | -8.1e-11 | -1.6e-09 | ×1.02 | -2.2e-09 | ×14.83 |
| qcyl-micron | 0 | 1e-6 | 1e-9 | cap 2.1205e-08 | 7, 58×29 | 6.21 s | +1.2e-07 | -7.7e-08 | ×0.98 | — | — |
| qcyl-micron | 1e3 | 1e-6 | 1e-3 | certified 1.2308e-05 | 4, 25×17 | 0.73 s | +4.7e-06 | -1.4e-09 | ×0.97 | -1.9e-09 | ×13.28 |
| qcyl-micron | 1e3 | 1e-6 | 1e-9 | cap 2.1205e-08 | 7, 58×29 | 5.83 s | +3.8e-04 | -5.1e-08 | ×1.01 | — | — |
| qcyl-micron | 1e6 | 1e-6 | 1e-3 | certified 1.2315e-05 | 4, 25×17 | 0.71 s | +4.4e-03 | -1.2e-09 | ×1.02 | -1.7e-09 | ×13.66 |
| qcyl-micron | 1e6 | 1e-6 | 1e-9 | cap 2.1464e-08 | 7, 58×29 | 5.85 s | +1.7e+00 (6, 51×29) | -4.9e-08 | ×1.06 | — | — |
| qcyl4 | 0 | 1e-6 | 1e-3 | certified 1.2610e-05 | 3, 23×17 | 1.15 s | +7.9e-11 | -1.5e-09 | ×1.09 | -2.1e-09 | ×13.88 |
| qcyl4 | 0 | 5e-2 | 1e-9 | cap 2.3001e-08 | 7, 63×33 | 13.63 s | +1.2e-07 | -7.1e-08 | ×0.92 | — | — |
| qcyl4 | 0 | -5e-2 | 1e-9 | cap 2.0810e-08 | 7, 63×33 | 11.86 s | +1.4e-07 | -6.7e-08 | ×0.99 | — | — |
| qcyl4 | 1e3 | 1e-6 | 1e-3 | certified 1.2610e-05 | 3, 23×17 | 1.00 s | +4.7e-06 | -1.1e-09 | ×1.03 | -1.7e-09 | ×11.32 |
| qcyl4 | 1e3 | 5e-2 | 1e-9 | cap 2.3001e-08 | 7, 63×33 | 11.04 s | +1.0e-03 | -5.2e-08 | ×1.09 | — | — |
| qcyl4 | 1e3 | -5e-2 | 1e-9 | cap 2.0811e-08 | 7, 63×33 | 11.57 s | +1.2e-03 | -4.8e-08 | ×1.06 | — | — |
| qcyl4 | 1e6 | 1e-6 | 1e-3 | certified 1.2618e-05 | 3, 23×17 | 1.05 s | +4.6e-03 | -1.4e-09 | ×1.01 | -1.9e-09 | ×11.51 |
| qcyl4 | 1e6 | 5e-2 | 1e-9 | cap 2.3686e-08 | 7, 63×33 | 12.14 s | +9.7e+02 (3, 30×25) | -3.5e-08 | ×0.93 | — | — |
| qcyl4 | 1e6 | -5e-2 | 1e-9 | cap 2.1412e-08 | 7, 63×33 | 11.27 s | +1.1e+03 (3, 30×25) | -2.8e-08 | ×1.00 | — | — |

**Where the time goes.** All figures are production, at the finest ε.

| fixture | `Composite::build`, share of `measure` | decompositions, share of `build` |
|---|---|---|
| bowed | 71% | 24% |
| saddle | 73% | 18% |
| micron row | 96% | 5% |
| qcyl4 | 96% | 5% |

The products, `cross_spans`, `dot_spans` and the X/Y/D/M̃ forms, are the rest of `build`.

**What A shows.**

- **Accuracy.** A per-cell centre buys at most 1.8e-6 of the bound at ε 1e-9 (saddle), 3e-6 at the saddle's 1e-12 cap, and 3e-4 on bowed at 1e-12. On the rational fixtures it buys at most 8e-8 relative. Where both per-cell variants ran, the per-cell shift recovers between 17% and 90% of what the rebuild recovers.
- **Cost.** The per-cell shift costs nothing measurable (×0.92–×1.12, inside the noise).
- The per-cell rebuild costs ×5 to ×217 **as prototyped**. That figure is the naive whole-patch decomposition once per cell: O(cells²), not a design cost. A window-local rebuild would decompose each cell's own window once. That bounds its cost by production's decomposition share (5–24% of `build`) plus bookkeeping. This bound is inferred from the split above. It was not measured.
- **Location of the whole-patch centre.** World zero and first control point coincide on bowed, whose `control[0]` is the origin. At the origin, world zero beats the bbox midpoint at 1e-12 by 1.6e-4, because `P − 0` is exact on bowed's dyadic net and `P − c₀` is not. Off the origin, world zero is the variant that loses: +1e-3 at 1e3, +0.4 to +3.0 relative at 1e6 on the integral fixtures, and +61 and +25 relative (62× and 26× the bound) on qcyl4 at 1e6 with |d| = 0.05. The two locations that sit on the patch, the bbox midpoint and the first point, differ by under 4e-6.

### Where the far-translate growth comes from

The bound does grow with the translate: the micron row rises 1.0006× at 1e6, matching its own ladder, and bowed's fixed-fit bound rises 2× at 1e6. No centre variant moves that growth. To test where it comes from, the same `f64` fit was certified where it was made, then moved home exactly and certified at the origin, and compared with the origin's own fit at the same ε:

| fixture | shift | d | fit made at the shift, certified there | the same fit moved home | the origin's own fit |
|---|---|---|---|---|---|
| bowed | 1e3 | ±0.05 | 9.25125e-10 / 9.25399e-10 | 9.25127e-10 / 9.25401e-10 | 9.24973e-10 |
| bowed | 1e6 | ±0.05 | 1.93933e-9 / 2.69798e-9 | 1.94303e-9 / 2.69049e-9 | 9.24973e-10 |
| saddle | 1e3 | ±0.05 | 3.84332e-10 / 3.84744e-10 | 3.84304e-10 / 3.84769e-10 | 3.84445e-10 |
| saddle | 1e6 | ±0.05 | 4.31560e-9 / 4.36994e-9 | 4.31007e-9 / 4.37638e-9 | 4.10531e-9 |
| micron row | 1e6 | 1e-6 (ε 1e-3) | 1.2315219747e-5 | 1.2315219747e-5 | 1.2307682515e-5 |
| micron row | 1e6 | 1e-6 (ε 1e-6) | 3.4531430448e-7 | 3.4531430448e-7 | 3.4493098638e-7 |

The bound goes with the **fit**:

- Moved home, the same fit keeps its far-translate bound. It stays within ±0.3% on the integral fixtures and is bit-identical on the micron row.
- A fit made at the origin certifies at the origin's number.

So the growth is the `f64` fit itself: its interpolation is solved in world coordinates, where an ulp at 1e6 is 1.2e-10. Bowed's sampled residual rises from 3.7e-10 to 9.8e-10 on the same 11×11 grid. That is also why bowed and the saddle cannot reach 1e-9 at 1e6 under any centre. No certification centre, whole or per cell, reaches this.

### (B) `patch_bound` with a whole-patch centre

**The micron row** is `a_micron_scale_offset_certifies_and_names_its_limit` in `crates/geom-brep/tests/offset_fit.rs`: the rational quarter cylinder, d = 1e-6, `hull_sup` pinned at 1.23077e-5. Its far-translate sibling is `a_patch_far_from_the_origin_certifies_as_well_as_one_at_it` in the same file. Production reproduces both: 1.2307682515e-5 at the origin and 1.2315e-5 at 1e6.

The table gives the floor and `hull_sup` relative to production, minus one, on the fixed fit. A positive floor change is a tighter floor. "Any point frame" means three frames that agreed to the last printed digit in every row: the whole-patch bbox midpoint, the cell-middle evaluation, and production's first point taken as an `f64` point.

| fixture | shift | d | fit ε | floor (prod) | floor Δ, any point frame | `hull_sup` Δ, any point frame | floor Δ, world zero | `hull_sup` Δ, world zero |
|---|---|---|---|---|---|---|---|---|
| bowed | 0 | 5e-2 | 1e-9 | 1.001233387856 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| bowed | 0 | -5e-2 | 1e-9 | 1.001233387856 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| bowed | 1e3 | 5e-2 | 1e-9 | 1.001233386950 | +4.3e-10 | -6.5e-11 | +4.3e-10 | -6.5e-11 |
| bowed | 1e3 | -5e-2 | 1e-9 | 1.001233386950 | +4.3e-10 | -7.6e-11 | +4.3e-10 | -7.6e-11 |
| bowed | 1e6 | 5e-2 | 1e-8 | 1.001232460078 | +4.4e-07 | -1.8e-07 | +4.4e-07 | -1.8e-07 |
| bowed | 1e6 | -5e-2 | 1e-8 | 1.001232460078 | +4.4e-07 | -1.8e-07 | +4.4e-07 | -1.8e-07 |
| bowed4 | 0 | 5e-2 | 1e-9 | 1.001245261069 | +1.0e-12 | +0.0e+00 | +1.0e-12 | +0.0e+00 |
| bowed4 | 0 | -5e-2 | 1e-9 | 1.001245261069 | +1.0e-12 | +0.0e+00 | +1.0e-12 | +0.0e+00 |
| bowed4 | 1e3 | 5e-2 | 1e-9 | 1.001245257780 | +1.7e-09 | -2.9e-10 | +1.7e-09 | -2.9e-10 |
| bowed4 | 1e3 | -5e-2 | 1e-9 | 1.001245257780 | +1.7e-09 | -2.9e-10 | +1.7e-09 | -2.9e-10 |
| bowed4 | 1e6 | 5e-2 | 1e-8 | 1.001241891188 | +1.7e-06 | -1.1e-06 | +1.7e-06 | -1.1e-06 |
| bowed4 | 1e6 | -5e-2 | 1e-8 | 1.001241891188 | +1.7e-06 | -9.4e-07 | +1.7e-06 | -9.4e-07 |
| saddle | 0 | 5e-2 | 1e-9 | 1.976996973004 | +5.1e-13 | +0.0e+00 | +5.1e-13 | +0.0e+00 |
| saddle | 0 | -5e-2 | 1e-9 | 1.976996973004 | +5.1e-13 | +0.0e+00 | +5.1e-13 | +0.0e+00 |
| saddle | 1e3 | 5e-2 | 1e-9 | 1.976996971872 | +2.9e-10 | -7.8e-11 | +2.9e-10 | -7.8e-11 |
| saddle | 1e3 | -5e-2 | 1e-9 | 1.976996971872 | +2.9e-10 | -1.0e-10 | +2.9e-10 | -1.0e-10 |
| saddle | 1e6 | 5e-2 | 1e-8 | 1.976995802730 | +3.0e-07 | -1.1e-07 | +3.0e-07 | -1.1e-07 |
| saddle | 1e6 | -5e-2 | 1e-8 | 1.976995802730 | +3.0e-07 | -1.3e-07 | +3.0e-07 | -1.3e-07 |
| qcyl-micron | 0 | 1e-6 | 1e-3 | 1.412832230339 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| qcyl-micron | 0 | 1e-6 | 1e-6 | 1.412832230339 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| qcyl-micron | 1e3 | 1e-6 | 1e-3 | 1.412832230339 | +0.0e+00 | +0.0e+00 | -4.2e-12 | +0.0e+00 |
| qcyl-micron | 1e3 | 1e-6 | 1e-6 | 1.412832230339 | +0.0e+00 | +0.0e+00 | -4.2e-12 | +0.0e+00 |
| qcyl-micron | 1e6 | 1e-6 | 1e-3 | 1.412832230339 | +0.0e+00 | +0.0e+00 | -4.4e-09 | +4.3e-09 |
| qcyl-micron | 1e6 | 1e-6 | 1e-6 | 1.412832230339 | +0.0e+00 | +0.0e+00 | -4.4e-09 | +3.3e-09 |
| qcyl4 | 0 | 1e-6 | 1e-3 | 1.414127244750 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| qcyl4 | 0 | 5e-2 | 1e-6 | 1.414127244750 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| qcyl4 | 0 | -5e-2 | 1e-6 | 1.414127244750 | +0.0e+00 | +0.0e+00 | +0.0e+00 | +0.0e+00 |
| qcyl4 | 1e3 | 1e-6 | 1e-3 | 1.414127244750 | +0.0e+00 | +0.0e+00 | -5.7e-12 | +0.0e+00 |
| qcyl4 | 1e3 | 5e-2 | 1e-6 | 1.414127244750 | +0.0e+00 | +0.0e+00 | -5.7e-12 | +0.0e+00 |
| qcyl4 | 1e3 | -5e-2 | 1e-6 | 1.414127244750 | +0.0e+00 | +0.0e+00 | -5.7e-12 | +1.1e-11 |
| qcyl4 | 1e6 | 1e-6 | 1e-3 | 1.414127245018 | +0.0e+00 | +0.0e+00 | -5.9e-09 | +5.7e-09 |
| qcyl4 | 1e6 | 5e-2 | 1e-6 | 1.414127245018 | +0.0e+00 | +0.0e+00 | -5.9e-09 | +1.9e-09 |
| qcyl4 | 1e6 | -5e-2 | 1e-6 | 1.414127245018 | +0.0e+00 | +0.0e+00 | -5.9e-09 | +2.9e-09 |

**What B shows.**

- **No certificate widens.** Giving up the per-span frame for a whole-patch one changes no offset certificate in the wider direction, on any fixture, at any station, including the micron row: its floor and `hull_sup` are bit-identical.
- **The rational arm** (micron row, qcyl4, the latter with 4 spans) does not move under any point frame. Only world zero moves it, by −4.4e-9 to −5.9e-9 on the floor at 1e6.
- **The integral arm moves, and in the tightening direction.** At 1e6 the floor rises 3e-7 to 1.7e-6 and `hull_sup` falls 1e-7 to 1.1e-6.
  - This is not the frame's **location**. Production's own first point, taken as an `f64` point, gives exactly the whole-patch number.
  - It is the frame's **type**. `integral_area_floor` subtracts the refined window's first point as an interval enclosure, so that enclosure's width enters every `P − c` a second time. Any point frame avoids that, wherever it sits.

### (C) A third reading: JETFRAME's `cell_origin`

C was cheap, so it is measured. JETFRAME's reading is the base evaluated at the cell's parameter middle, and it is exactly the `c_k` of A's two per-cell variants and the cell-middle frame of B:

- For `offset_fit`, it is the per-cell column of A1 and A2.
- For `patch_bound`, it agrees bit for bit with the whole-patch frame on every fixture.

One `cell_origin`-style point therefore serves both consumers at the accuracy measured here. The only cost it carries is `offset_fit`'s choice between a shift (free, partial gain) and a rebuild (full gain, cost bounded only by inference).

### What this settles, and what it does not

**Settled, on these fixtures:**

- `offset_fit`'s whole-patch centre costs it at most 1.8e-6 of its bound at ε 1e-9 and 3e-4 at 1e-12, relative to the best per-cell centre measured.
- The per-cell shift form of a per-cell centre costs no measurable time.
- `patch_bound` loses nothing by reading a whole-patch point frame. It gains up to 1.7e-6 on the floor at 1e6, and that gain comes from the frame being a point rather than from where it is.
- The far-translate growth on every fixture is the `f64` fit's, not the composite's centre. No unification moves it.
- Containment held under every variant.

**Not settled:**

- **The cost of a window-local per-cell rebuild.** It is bounded above by inference only: production's 5–24% decomposition share. The prototype measured the naive O(cells²) form.
- **Bases beyond these.** All are small, smooth and patch-sized near 1 m. Larger multi-span rational bases, high-degree bases and patches far from unit extent are unmeasured. The two multi-span controls agree with the single-span fixtures.
- **Translates along a single axis**, or past 1e6, were not run.
- **The interval-valued frame in `integral_area_floor`.** Whether it should become a point frame is a separate question from the centre this row asks about. It is recorded here because it is what moves (B)'s numbers.

Probe and prototype: `~/.local/share/cad-work/encl-recentre/`, off-repo. The probe runs only against the reverted prototype, so no `#[ignore]` row is kept.

## The design (2026-12-14)

**The two centres stay as they are.** The frame a net is read about (`w·(P − c)`) changes only rounding: every certified quantity is the same set in ℝ wherever `c` sits. The measurement shows that its location among on-patch points is immaterial. `offset_fit` keeps its whole-patch bbox-midpoint `Origin`, and `patch_bound`'s rational arm keeps its per-span first point. No per-cell shift or rebuild is built into `offset_fit`.

**What a frame must be: an exact point, close to the data.** World zero costs up to 62× the bound at a 1e6 translate. An interval-valued frame adds its own width to every `P − c`, and that width is the whole of what moved in table (B). Being close to the data cannot be expressed in a type, so the frame's doc states it. Being an exact point is made part of the type:

- **`polynomial_area_pieces` reads no frame.** The integral area floor uses only differences of `P − c`, so the frame cancels in ℝ and only adds width. It subtracted the refined window's first point, which is an interval, and that was the measured defect.
- **`CellBlock::Points` takes its frame through two doors, and nothing else.**
  - **The block's own first point, at `T`.** This door is generic. `stretch_pieces` and the curve side's `HomogeneousSpan::of` use it. It re-enters nothing, and it reads `P₀ − P₀` as an exact zero, so a wide first point does not enter twice.
  - **An exact `f64` point.** This door exists only on the block at concrete `Interval`, and it lifts the point with `Interval::from_f64`, gate class `concrete`. Every caller that chooses its own frame is at `Interval`: `patch_bound::rational_cells`, `props/quad/cells.rs`, `ssi/enclose.rs` and `geom`'s `quotient_pieces`. Each of them stops wrapping or rounding its point by hand.

  The variant's fields are private, so a `[T; 3]` interval frame cannot be written around the doors. Whether they are constructors on the block or a small frame type is the implementer's choice.
- **No generic `f64` frame.** A `T::from_f64` lift in generic code is debt under DL5.2 and the from-f64 gate. A place step does not fit either: a frame is not a place, since nothing read at it depends on where it sits, and a place's meaning at `Sym` would make frame-invariant results refuse. No caller needs one at any other scalar. If one ever does, its door is added then, with that scalar's meaning stated. If such one-off lifts of a value no result depends on start to accumulate, they are unified then (Ev, PR 9233).
- **No location rule and no finiteness door.** A non-finite frame poisons the cell, and the cell then refuses (D4). `recentre_origin`'s fallback from non-finite to `0.0`, and the "silently" comment beside it, go.

**The docs say what is true.** `patch_bound::comp_nets`, `offset_fit::channel` and `offset_fit::recentre_origin` no longer describe a seam between the two centres. Each states the rule above. The generic sites' docs say that their frame is the first point at `T`, and why.

**Not measured:** large or high-degree multi-span rational bases, patches far from unit size, and translates along a single axis or past 1e6. A long multi-span base is the case that could bring back a per-cell centre in `offset_fit`. Wide interval control points reaching the generic first-point door have not been checked.

## Closed

2026-12-14. PR 9253 carries out the design above.
- **`polynomial_area_pieces` reads no frame.** It builds the grid from `points` directly.
- **`CellBlock::Points(PointBlock)` has private fields** and two doors:
  - `CellBlock::points`: the first point at `T`, with `P₀ − P₀` an exact zero. Used by `stretch_pieces`; `HomogeneousSpan::of` reads its first point the same way.
  - `CellBlock::<Interval>::points_about`: an exact `f64` point, lifted with `Interval::from_f64` and marked `concrete`. Used by `patch_bound::rational_cells`, `props/quad/cells.rs`, `ssi/enclose.rs` and `geom`'s `quotient_pieces`.
- **`offset_fit::recentre_origin`** has no fallback from non-finite to `0.0`.
- **The docs** on `comp_nets`, `channel` and `recentre_origin` state the rule.
- **Pins.** The micron row, its far-translate ladder and the rational floors are bit-identical. On `bowed()` the integral floor rises at every station: +4.4e-7 relative on rung 0 at 1e6 and +9.3e-6 on rung 1. `hull_sup` falls (−1.8e-7 relative at 1e6). No committed pin had to move. The numbers are in the PR body.
- **Residue:** `first-point-frame-on-wide-interval-points-is-unmeasured` (encl).
