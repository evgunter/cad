---
id: main-red-two-cones-through-one-apex-escalate-at-1e-6
kind: issue
title: main red at ε = 1e-6: two_cones_through_one_apex_build_across_the_pose_families escalates on a face's departure
status: closed
opened: 2026-12-26
closed: 2026-12-26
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

## Closed (GREEN, lane B, round 11)

Passes at ε = 1e-6 on main `586a3724ca6` (run locally). Bisected locally over the merges from `6530dffcc5b`: settled on main by SECTARMS's PR 10478 (`b2846c74bc9`, "A corner is cut clear of what it is read against"; still red at `81dc30a8f90` just before it). That PR moves the direction at which a corner of half a turn or more is cut in two clear of whatever the corner is read against, so the kernel no longer reads its own cut within ε of the other cone's face. None of it traces to nearpoint.
