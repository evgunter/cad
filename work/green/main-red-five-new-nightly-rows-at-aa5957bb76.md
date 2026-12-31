---
id: main-red-five-new-nightly-rows-at-aa5957bb76
kind: issue
title: Five new reds in the 12-31 nightly at aa5957bb76
status: open
opened: 2026-12-31
priority: P1
cost: M
---


The 12-31 nightly (run 52908211335, main at aa5957bb76) fails 108 tests (156 on 12-30), 5 of them not failing on 12-30. Each is greened per the charter: re-blessed with the merge's reason, or pinned at main's reading with a P2 on the owner of the bisected merge; a fuzz seed (draft_fuzz) is held on its owner's row.

The nightly's two CI alarms are red for the first time. The mode alarm (mindful, demand fits the runners) is answered by PR 12402 (to normal). The latency alarm (PR runs that did work took 26.1 min at the median, p90 32.3, against a limit of 20) is not a red test and is not held here.

| test | failed at ε |
|---|---|
| `mesh::all quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` | 1E-06  |
| `mesh::all route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes` | 1E-06 default least  |
| `sweep::all a_ringed_wall_divided_by_a_carried_chord::a_wall_holding_one_balls_ring_is_divided_by_the_others_chord` | 1E-06  |
| `sweep::all a_torus_wall_corner_against_its_cutting_plane::the_lens_holds_in_every_pose` | 1E-06 default least  |
| `sweep::all draft_fuzz::a_served_draft_is_the_oracles` | 1E-06  |
