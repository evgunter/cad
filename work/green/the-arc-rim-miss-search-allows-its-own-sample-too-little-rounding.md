---
id: the-arc-rim-miss-search-allows-its-own-sample-too-little-rounding
kind: issue
title: no_arc_rim_certifies_under_its_miss reds at a seed whose sampled miss is just past the row's own rounding allowance
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Seen in geom-brep's slow set at ε = 1e-6, on a branch that touches neither
`pcurve_cache` nor `edge_nurbs`:

```
f64: envelope 1.1102230246251565e-16 under the sampled miss 5.020235791324943e-15
(ArcRow { radius: 0.22611503062860605, h: 3.060343543006611,
  ends: [710.5710844701107, 20.504479856619227, 0.6511560845000522],
  normal: [0.04061338206073115, 0.04061338206073115] });
reproduce with CAD_FUZZ_SEED=0x3e2118ce66759cd8 CAD_FUZZ_EFFORT=1
```

(`crates/geom-brep/src/pcurve_cache/iso_arc_weight_search.rs`,
`no_arc_rim_certifies_under_its_miss`.)

The row compares the envelope with the sampled miss less `eval_rounding`
(`iso_arc_weight_rows.rs`), `16 · f64::EPSILON · radius · skew`. By hand, the
skew here is `√(710.57 / 20.50) = 5.89`, so the allowance is 4.7e-15 and the
sample is past it by about 3e-16. Both numbers are far under any ε, and the
likely reading is that 16 units are too few for an arc this close to a half
turn. That is not shown: the exact miss of the row was not taken.
`scripts/oracles/iso_arc_weight_miss_mpmath.py` re-derives it at 50 digits,
and says whether the envelope holds it or the certificate is short.
