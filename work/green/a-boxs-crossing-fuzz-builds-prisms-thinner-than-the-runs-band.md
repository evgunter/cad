---
id: a-boxs-crossing-fuzz-builds-prisms-thinner-than-the-runs-band
kind: issue
title: census::pierce_fuzz::over_boxes::a_boxs_crossing_answer_is_every_members is red at ε 1e-6 on every seed: it draws profiles down to 1e-7 wide and builds them at the run's tolerance
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found while verifying PR 10180, 2026-12-23. Red on main itself
(567b660a3a), so it is not that PR's.

At `CAD_TOLERANCE_EPS=1e-6` the row fails at every one of 40 seeds (1 to
40). At 1e-9 and at 1e-12 it fails at none of them. Seeds seen first:
`0xc37201cf8d8c72a6` (main) and `0x730aecc92c915e58`.

The failure is the fixture's, before any crossing is read.
`a_boxs_crossing_answer_is_every_members`
(`crates/topo/src/census/pierce_box_fuzz.rs:110`) draws its band from
`EPS` and its half-width `w` from `max(30ε, 1e-7)` of that drawn ε, but
`read_box` (`:99`) builds the prism at `Tol::witness()`, the run's. So a
run at 1e-6 is asked for walls microns wide or less, and `prism_z`
unwraps

```
DescriptionUncertified { edge: Minted, error: Escalated { check: ParamSpan,
  cause: Indeterminate { margin: 8.0e-6, band: { zero: 1e-6, escalate: 1e-5 },
  predicate: "interval_span_forward" } } }
```

Repro: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p topo --all-features --lib -E 'test(=census::pierce_fuzz::over_boxes::a_boxs_crossing_answer_is_every_members)'`.

## Done when

The row builds each prism at a tolerance its drawn width stands clear of,
and it passes at the three ε without a fixed seed.
