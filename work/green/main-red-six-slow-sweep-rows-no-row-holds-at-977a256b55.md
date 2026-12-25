---
id: main-red-six-slow-sweep-rows-no-row-holds-at-977a256b55
kind: issue
title: main red: eight slow sweep rows of the 12-25 nightly are on no row
status: open
opened: 2026-12-25
priority: P1
cost: M
---

The nightly of 2026-12-25 (run 51731502766, head `977a256b551`), nine of its
ten full shards (the fourth of five at the least ε was still running). No row
names these eight. Every other red of the nine shards is named by some row,
matched by the test's name alone, so a closed row, or one that names the test
for another reason, counts there too; or it is in a file that SCALAR's own PRs
wrote, and SCALAR mends it.
SCALAR's orchestrator read this far and no further than each panic.

| row (`crates/sweep/tests/`) | red at | what it says |
|---|---|---|
| `a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again` (`:68`) | default, least | "the boss shaves off: `JoinCarrierUnsupported { edge: 30v5, carrier: Nurbs, closed: false }`" |
| `the_cone_poses_read_elsewhere_build_through_their_door::a_ball_through_a_conical_holes_apex_in_the_air_refuses_typed` (`:635`) | 1e-6, least | the ball of radius 1.3 about (0, 0.8, 0), in place, first, `∪`: expected to refuse at its guard, and a body is built |
| `self_intersection_proves_injectivity::a_section_seam_is_chosen_without_refusing_at_interval` (`:12103`) | least | the pencil's cut toward −π/4 at `Interval`: `LoopSelfMeetingUndecided`, `CoplanarSubSide` undecided over ±4.32e-12 |
| `contact_edge_must_carry::a_flat_and_a_tiny_corner_ball_are_told_apart_past_the_depth_floor` (`:667`) | least | `Uncertified { arm: Departure, spent: Some(40) }` |
| `a_ball_and_rod_boolean_reads_what_its_doors_keep::the_unit_ball_and_the_rod_read_what_their_doors_keep` (`:115`) | 1e-6 | a pinned count: `SpanCuts { spans: 1256, again: 440 }` |
| `a_ball_and_rod_boolean_reads_what_its_doors_keep::the_unit_ball_less_the_stub_bounds_each_certified_curve_once` (`:115`) | 1e-6 | a pinned count: `SpanCuts { spans: 984, again: 357 }` |
| `self_intersection_proves_injectivity::a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds` (`:12608`) | least | "the cut splits": `LoopSelfMeetingUndecided`, `CoplanarSubSide` undecided over ±4.28e-12, as the section seam's row |
| `a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume` (`:227`) | 1e-6 | "CROSSING BUILT, corners true: 3": a random draw, which may not repeat |

- **The second is right, and its row is out of date.** On main
  `788450b7e3b` the pose builds at 1e-9, 1e-6 and 1.37e-12, and the body
  agrees with its closed-form volume and four points for every op, order and
  pose (`balls_in_the_plate(HOLE_FLOOR, …)`, the oracle of the row above it).
  SCALAR moves the pose to the building row; when that is on main, this line
  of the table goes.
- The first is a refusal where a plain barrel came back, at the default ε. It
  is red with the same message on main at `229dae4d8a`, `d91aac83bb`,
  `232fb375b9` and `6eef550e4d`, so PR 10934 did not make it. The boss
  unites; it is the subtraction that takes it off again that refuses. Not
  bisected. `work/splice/joining-a-spline-carrier-is-unbuilt.md` holds the
  refusal. PR 11058 brings a row for this test alone; when that is on main,
  this line of the table goes.
