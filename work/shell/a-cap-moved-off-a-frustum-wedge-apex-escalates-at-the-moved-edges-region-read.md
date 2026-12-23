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

## It is red on main (run 2026-12-07)

Hosted probe run 47926387714 on main `d8600e4374` (`sweep`, slow set, default ε): 27 red of 4,325, this row among them; the same 27 rows by name as on PR 8686's branch and with its cap put back (runs 47904696080, 47916421456). So it does not turn on the mesher.

## Where it came from: read

- The row is not among the reds of main's nightly on `059359cd12` (run 47756289266, 2026-12-07 05:26Z, default ε, slow set included).
- The predicate it refuses at, `offset_moved_edge_in_region`, entered `crates/topo` with PR 8677 (`git log -S`: `0b3219ce6a`, `8147c0356c`), merged 2026-12-07 11:25Z, after that nightly's head.

The move is 9e-10 m, under the zero band, and the margin read is 1.8e-9, inside the band (1e-9, 1e-8). Whether the row's pose should refuse there now (and its expectation move) or the moved-edge read should decide it is this program's call; `a-moved-edges-region-reads-the-dihedral-at-one-point` is on the same read.

**2026-12-23 (NEARPOINT, PR 10168).** Still red on main `08d1119f6` at the
default ε, and red the same way at 1e-6: `offset_moved_edge_in_region`
escalates there with a margin of `1.7999e-6`, `1.8ε` as at 1e-9.
