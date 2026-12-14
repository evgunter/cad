---
id: mesh-tests-all-runs-twice-its-pre-7801-time-and-the-lead-is-ssi
kind: issue
title: mesh's tests/all runs about twice its pre-7801 time after the refine fix; the time is unattributed and gdb puts it in SSI
status: open
opened: 2026-12-10
priority: P2
cost: M
---


Cut from the P0 row `main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours` when PR 8921 closed it (INSIDE orchestrator's ruling, 2026-12-10).

## What is measured

- `cargo test -p mesh --features budget --test all` takes **257.6 s** on PR 8921's branch, against 679.8 s on main `fb1154b5`. Both runs were on one idle 4-core box at the mesh budget job's profile env, with `CARGO_INCREMENTAL=0`.
  - On 2026-11-21 it took 137 s, but with 322 tests rather than 352, and at a profile that was not recorded. So the comparison mixes profiles, and **the gap is unattributed**.
  - Before PR 7801, `.config/nextest.toml`'s notes recorded the slow rows from a debug run beside another lane's build, which is not comparable either.
- **The lead is SSI.** The PR 8921 reviewer took gdb samples of `quadric_pair_sections::a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders` on that branch. None was in `spline_incidence::refined`; all were in SSI:
  - `exhaust::sweep`, `accounts` and `contained_in`;
  - `speed_pieces_by_span`;
  - `span_restrict`;
  - `march`.
- On that branch, `mesh`'s slowest rows under nextest (four at a time) are:
  - `spline_section_trims::a_cone_against_a_ball_on_its_flank_meshes`, 91 s;
  - `quadric_pair_sections::a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders`, 78 s;
  - `spline_section_trims::a_cone_against_a_tilted_rod_meshes`, 74 s.
- **Not re-timed** since the refine fix: the four `sweep` rows the P0 row lists. They are `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`, `reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`, `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`, and `section_end_poses::a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds` at ε 1e-9.

## A lever, measured and not built

The same carrier is refined to its Bézier pieces again and again by `curve_face::composite::walk::pieces`. A temporary counter counted refines against distinct nets:

| test | refines | distinct nets | most refines of one net |
|---|---|---|---|
| `lift_probes::the_spline_section_bodies_read_lifts_that_close` | 64 | 27 | |
| `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` | 256 | 121 | |
| `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall` | 256 | 41 | 18 |

Keeping a carrier's pieces would remove those repeats, but who holds them and for how long is a design question. Each refine is now `O(n + p²·insertions)`, so this is no longer the bulk.

## Done when

The gap is attributed, by profiling `mesh`'s slowest rows at the mesh budget job's profile against a like build before PR 7801, and either fixed at its cause or measured, bounded and accepted. The four sweep rows above are also re-timed.
