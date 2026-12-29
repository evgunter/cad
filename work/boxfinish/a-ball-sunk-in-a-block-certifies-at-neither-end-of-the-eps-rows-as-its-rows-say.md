---
id: a-ball-sunk-in-a-block-certifies-at-neither-end-of-the-eps-rows-as-its-rows-say
kind: issue
title: A ball sunk in a block certifies no leaf at the least eps, and certifies one with rule D off at 1e-6, since PR 11896 added its rows
status: open
opened: 2026-12-28
priority: P2
cost: E
---


`editor-core::all a_ball_sunk_in_a_block_certifies_over_its_height_interval`
(`crates/editor-core/tests/a_ball_sunk_in_a_block_certifies_over_its_height_interval.rs`)
came with BOXFINISH PR 11896 ("The sine and cosine of an arcsine's multiple
have a closed form", merge `8faa14b1ac1`, 2026-12-27). Three of its rows fail
at an ε row other than the default, at that merge and on main `97d835719df`
(2026-12-28) alike. The nightly of 2026-12-28 (run 52231440220) was the first
to run them.

- **At the least ε**, `a_block_less_a_ball_sunk_in_its_top_certifies_over_the_balls_height`
  and `a_block_and_a_ball_sunk_in_its_top_meet_and_unite_over_the_balls_height`:
  the one leaf of ±1 µm does not certify (0 of 1), the cut and the meet alike.
- **At 1e-6**, `a_block_less_a_sunk_ball_is_refused_with_the_closed_forms_off`:
  the leaf certifies with `root_angles` off (1 where 0 is pinned). So at that ε
  rule D is not what certifies it, which is what the row asks.

Each is pinned red at the ε it fails at (GREEN, lane C, round 14). At the
default ε the three hold. Why the leaf refuses at the least ε, and what
certifies it at 1e-6 with the rule off, were not looked into.

## Done when

The rows hold at every ε row, or each states the ε it holds at with the reason
the others differ, and the wrappers come off.

`CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p editor-core --test all -E 'test(a_ball_sunk_in_a_block_certifies_over_its_height_interval)'`
