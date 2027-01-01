---
id: main-red-five-new-nightly-rows-at-aa5957bb76
kind: issue
title: Five new reds in the 12-31 nightly at aa5957bb76
status: closed
opened: 2026-12-31
closed: 2026-12-31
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

## Lane A: all five (2026-12-31, GREEN round 20)

Each bisected over main's first-parent merges between the 12-30 nightly (`e530b1350bc`) and
this one, debug at opt-level 1, and run alone on main `1d75033cb6d`.

- **Re-blessed:** `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes`.
  Only the pipe cut on a tilt moved, at every ε alike: the same K stream, 22 vertices,
  40 triangles, 4 faces and volume 9.135495621, new bytes. It moved at SECTCONE's PR 12113,
  where a plane and a cylinder read their own region, so the tilted section starts at a new
  phase of the same locus.
- **Pin off:** `a_torus_wall_corner_against_its_cutting_plane::the_lens_holds_in_every_pose`
  passes at every ε since SECTARMS's PR 12387 (a round hole square to a ball's poles builds
  where it refused `RingWinding`). ONEROUND's row for it is closed.
- **Pinned at 1e-6, on SECTARMS:** `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`
  and `a_ringed_wall_divided_by_a_carried_chord::a_wall_holding_one_balls_ring_is_divided_by_the_others_chord`.
  Both turned at PR 12221: a ball and a cylinder in common now refuse their result for a
  pole inside a ball face (`ChartSingularityNotAVertex`):
  `work/sectarms/a-ball-and-a-cylinder-in-common-refuse-a-pole-inside-a-face-at-1e-6-since-pr-12221.md`.
- **A fuzz seed, held on NEWVERBS at P1:** `draft_fuzz::a_served_draft_is_the_oracles` at
  `0x748104bded2e3ebb` serves a draft whose boundary winds twice about a point, at all three
  ε, and did so at the 12-30 nightly's main too:
  `work/newverbs/a-served-draft-of-a-steep-angle-winds-its-boundary-twice-at-one-seed.md`.

None traces to nearpoint.

