---
id: main-red-two-cones-through-one-apex-escalate-at-1e-6
kind: issue
title: main red at ε = 1e-6: two_cones_through_one_apex_build_across_the_pose_families escalates on a face's departure
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Finding

Found by SECTARMS while running the cone rows for PR 10907, slow set
included. `crates/sweep/tests/a_cone_apex_meets_a_vertex.rs:587`,
`two_cones_through_one_apex_build_across_the_pose_families`, fails with
`CAD_TOLERANCE_EPS=1e-6` on main `6530dffcc5b` and on that PR's head
alike. It passes at 1e-9 and at 1.37e-12.

```text
10/10, near-coaxial, tipped: the intersection Escalated(AskedReading { decision: Coincidence(SectorSide, Moot), diag: Indeterminate { margin: MarginDiag(Value(-1.214583470461432e-6, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-6, escalate: 9.999999999999999e-6 }, predicate: Some("topo::SectorPairRead::FaceDeparture") } })
```

The margin, 1.2 ε, is inside the band. So either the pose is honestly
undecided at this ε and the row should not ask it there, or the reading is
wider than it has to be. Not traced.
