---
id: main-red-two-copies-read-their-class-by-order-at-a-fuzz-seed-and-five-contact-rows-pass-the-fast-bar
kind: issue
title: "Main red: two copies read their class by order at a fuzz seed at the least eps, and five contact and edge-wedge rows pass the fast-set bar"
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-28
pr: 12080
---

Met by the tangent-circle-clear lane (`sectcone/tangent-circle-clear`, CI 51663306503 on `5b7115f4e1`, main `387dce551a` merged in), whose diff does not touch `crates/geom-brep/src/contact*` or `edge_wedge.rs`.

## The order row

`geom-brep` `contact::tests::two_copies_rows::two_copies_read_the_class_of_their_leave_directions` (`crates/geom-brep/src/contact/tests/two_copies_rows.rs`, the assert at ~461) is red at ε 1.37e-12 (the least) at fuzz seed `0x7bf61e50a569a312`:

    1 pairs turn on the order or the direction:
    round 73 cross theta -1.1671804021788214e-3: crossing Negative / swapped crossing Negative / mirrored none

It replays red on a clean worktree of main `29367e7b02`:

    CAD_FUZZ_SEED=0x7bf61e50a569a312 CAD_TOLERANCE_EPS=1.37e-12 cargo test -p geom-brep --lib two_copies_read_the_class_of_their_leave_directions

The same command with no seed passed there (another seed).

## The fast-set bar

The same CI run's fast-set time bar (1.0 s) reds on five rows, each over it alone on the runner (1.23x the median one):

- `contact::tests::two_copies_rows::two_copies_read_the_class_of_their_leave_directions`, 3.6 s alone;
- `contact::two_walls_rows::a_class_of_two_walls_on_their_own_knots_holds_about_the_edge`, 3.9 s;
- `contact::two_walls_rows::runs_of_breakpoints_read_alike_every_way`, 3.4 s;
- `contact::two_walls_rows::a_class_at_a_box_is_the_f64_one_or_none`, 1.6 s;
- `edge_wedge::tests::a_sine_against_the_stations_sign_is_not_carried_by_a_long_turn`, 3.9 s.

None is in `.config/nextest.toml`'s slow set on main `387dce551a`.

## Done when

The order row reads one class in every order and direction at that seed (or the reading is refused by name), and the five rows are under the bar or in the slow set with their hosted times.

## Closed 2026-12-28 (GREEN, lane C, PR 12080): settled on main

- **The order row** passes on main `37effee9858` at the least ε with seed
  `0x7bf61e50a569a312`. Bisected: red at `29367e7b02` and through PR 10887's
  first parent `69a2beeaa57`, green from BOXFINISH PR 10887 ("Two copies of an
  edge read from either end: the test asks only what rounding leaves", merge
  `8fcbce5be0a`, 2026-12-24), which holds an edge and its mirror to one class
  only where the edge owes it. The loose bound behind it is BOXFINISH's
  `work/boxfinish/a-smallest-piece-where-an-edge-slows-bounds-its-sine-far-past-its-size.md`.
- **The five rows over the fast-set bar** are in `.config/nextest.toml`'s slow set
  since ATTEMPTS PR 10501 (merge `5c8936484f6`, 2026-12-24).
