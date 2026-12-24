---
id: a-near-coaxial-cusp-passes-tier-3-as-built-and-escalates-turned
kind: issue
title: A cusp of two near-coaxial walls passes tier 3 as built and escalates once turned
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

`a_cusp_whose_walls_part_definitely_builds_legal`
(`crates/sweep/tests/a_tangent_joint_on_near_concentric_carriers.rs`) extrudes
two arcs whose centres are 40ε apart. The body passes tier 3 as built. Turned
0.7 rad about the axis (2, 3, 6)/7 through (0.3, −0.2, 0.1) it does not:

```
EdgeCertification { edge: 5v1, error: Escalated { check: TangentParallel,
  sample: 1, cause: Indeterminate { margin: 1.55e-9, band: 1e-9 … 1e-8,
  predicate: "geom_brep::CertifyRead::TangentNormalParallel" } } }
```

`f64`, default ε. It shows at `topo::geometric`, before the embedding question
is asked, so a valid body stops being one for being moved.

Not traced: what the 1.55e-9 is made of, and whether the cusp 100ε apart
escalates too.
