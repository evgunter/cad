---
id: the-general-pose-torus-germ-unions-that-build-have-no-volume-truth
kind: issue
title: The general-pose torus germ unions that build since the torus chart are held to no volume of their own
status: open
opened: 2026-11-10
priority: P2
cost: M
---


Filed by the rotational lane's stage 3 (`spiricarm/rotational-lane-torus`), a
disclosed gap of its own.

## What

Once every trimmed torus face reads through the rotational lane, these
general-pose unions build where they stopped at the result gate's
volume, and their rows are re-pinned to a seamed body only:

- `crates/sweep/tests/germ_torus_components.rs`: the drum at placements
  0, 1, 2, 4 and 5, the ball at placement 5, and the two donuts at
  placement 2, each in both member orders;
- `crates/sweep/tests/germ_sphere_torus_placements.rs`
  `a_ball_against_a_donut_carries_onto_the_torus_and_builds`: four
  unions of a ball and a donut.
- `demos/tour/src/teapot.rs` wall 2: the handle ∪ the vessel composes,
  and its probe is retired to that assertion; the joined teapot has no
  volume of its own either (`work/splice/curved-demo-joins-build.md`).

A body that builds passed tier 3, its volume included, but nothing holds
that volume to a truth computed apart from the lane, and a wrong torus
term would read as an improvement. The donut against a rod in its
symmetric poses is held to a slicing oracle
(`crates/sweep/tests/common/donut_slices.rs`); these poses are general
(a turned donut, a tilted drum), where a line meets the torus at a
quartic's roots.

## Done when

Each of these bodies is held to an independent volume: a slicing oracle
that reads a line against a turned torus (the quartic's real roots,
bracketed and bisected) and against a ball or a drum, or a closed form
where one exists. Inclusion–exclusion over the operands is not
admissible.

## Read 2026-12-26 (nothing run)

- **Part done.** An oracle that reads a line against a donut in general pose exists: `crates/sweep/tests/common/donut_lines.rs` (the quartic's roots bracketed and bisected on a fixed grid, `OFF` = 3e-6), for a rod or a second donut outside a donut about `y`.
- The two-donut unions that build are held to it: `two_donuts_in_general_pose_pass_the_germ_mint` passes `Some(&two_donuts)`, at placements 2 and 3.
- **Still bare,** each with a doc line naming this row: `a_drum_against_a_moved_donut_passes_the_germ_mint` (`None`, now all six placements build), and the four unions of `a_ball_against_a_donut_carries_onto_the_torus_and_builds`. `a_ball_round_the_donuts_axis_passes_the_germ_mint` passes `None` too.
- A union with no truth in `germ_torus_components.rs` is held to a bracket, `max(V_a, V_b) ≤ V ≤ V_a + V_b`, which a small wrong torus term passes.
- Next step: the drum is a rod, which the oracle's module doc already covers, so likely only a call in the donut's frame; the ball needs a new ball-outside-donut function beside `donut_outside`. `teapot.rs` was not read.
