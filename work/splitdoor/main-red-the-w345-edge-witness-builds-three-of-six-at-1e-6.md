---
id: main-red-the-w345-edge-witness-builds-three-of-six-at-1e-6
kind: issue
title: main red at 1e-6: the_edge_and_twin_witnesses_build builds three of six runs of w345 nt e1 a11.7, five wanted
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: E
---


`near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`
(`crates/sweep/tests/near_tangent_pierce_poses.rs`) fails at ε = 1e-6 on
main at `c0ebea16d`, run alone:

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run --tests -p sweep \
  -E 'test(the_edge_and_twin_witnesses_build)'

w345 nt e1 a11.7 d-1e-7: 3 of 6 built, 5 wanted:
```

No run is wrong; two that built now refuse. It passes at 1e-12, and at
1e-9 the row skips itself. Found by SECT's
`sect/projected-certificate-cost` lane, whose branch reads the same. Not
bisected: which change on main moved it, and what the two runs refuse
with, are not known.

## Closed (2026-12-24, tracker clean-up): merged into `the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097`

The same finding is `work/scalar/the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097.md`, which bisects the red to PR 10097. The pin in `crates/sweep/tests/near_tangent_pierce_poses.rs` cites that row, not this one.
