---
id: a-cap-moved-off-a-frustum-wedge-apex-escalates-at-the-moved-edges-region-read
kind: issue
title: sweep slow row a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge refuses its offset at the default eps: offset_moved_edge_in_region escalates in the ambiguity band
status: open
opened: 2026-12-07
priority: P2
cost: M
---


Filed by the TESSLANE orchestrator from a hosted probe on PR 8686's branch (the mesher's angular cap), whose change this row does not reach.

## Measured

`sweep::all a_plane_moved_to_a_cone_apex::a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge` (slow set), default ε, hosted probe run 47904696080 on `1994a7a034` (PR 8686's branch with main `d8600e4374` merged):

```
panicked at crates/sweep/tests/a_plane_moved_to_a_cone_apex.rs:478:37:
FaceKey(1v1) by 9.000000000000001e-10: the offset refused Escalated { source: Indeterminate { margin: MarginDiag(Value(1.7999998991324873e-9, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 }, predicate: Some("offset_moved_edge_in_region") } }
```

The panic is `topo::replace_face_offset`'s refusal, raised before the test meshes anything.

## Where it came from: read, not run on main

- The row is not among the reds of main's nightly on `059359cd12` (run 47756289266, 2026-12-07 05:26Z, default ε, slow set included).
- The predicate it refuses at, `offset_moved_edge_in_region`, entered `crates/topo` with PR 8677 (`git log -S`: `0b3219ce6a`, `8147c0356c`), merged 2026-12-07 11:25Z, after that nightly's head.
- No run of this row on main after PR 8677 has been read; the next nightly is the measurement.

The move is 9e-10 m, under the zero band, and the margin read is 1.8e-9, inside the band (1e-9, 1e-8). Whether the row's pose should refuse there now (and its expectation move) or the moved-edge read should decide it is this program's call; `a-moved-edges-region-reads-the-dihedral-at-one-point` is on the same read.
