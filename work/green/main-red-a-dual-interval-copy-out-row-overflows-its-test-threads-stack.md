---
id: main-red-a-dual-interval-copy-out-row-overflows-its-test-threads-stack
kind: issue
title: sweep's review_copy_out_1::three_dual_interval_bodies_copy_out_to_their_interval_builds overflows the default test-thread stack in a plain local debug build (green at the gate's profile)
status: open
opened: 2026-12-19
priority: P3
cost: M
---


Found by `boxfinish/two-doors` (PR 9104) when it ran its rows after merging main, in a plain local debug build: every crate at opt-level 0 and `RUST_MIN_STACK` unset. There, `cargo nextest run -p sweep -E 'test(three_dual_interval_bodies_copy_out_to_their_interval_builds)'` aborts with `has overflowed its stack` (SIGABRT) in 0.7 s, at `origin/main` `eb7d6574d6` (a clean worktree) and on the PR's head alike. With `RUST_MIN_STACK=67108864` the same build passes it in 2.0 s.

**It is not red at the gate.** The gate's profile builds the libraries at opt-level 1, the integration binaries at opt-level 0, and sets `RUST_MIN_STACK=8388608` (`.github/workflows/ci.yml:433-465`). The row passes there on both trees, and on the PR's hosted run (0.198 s). PR 9104's two reviewers measured both trees at that profile.

So the cost is to a local run at the plain dev profile: the row needs more than the default test-thread stack at `Dual<Interval>` with nothing optimised. What path is that deep is not measured. Nor is when it outgrew the default.

**Owed.** Either say in the workspace's test notes that local runs take the gate's `RUST_MIN_STACK`, or find the deep path and shorten it.

## A second row (2026-12-24, from PR 10471)

`editor-core`'s `a_flush_pair_unions_over_a_box_interval::a_disc_standing_on_another_unions_over_a_box_on_its_turn` overflows the same way in a plain local debug build, on main at `1cc86ea66c` and on the PR alike. It aborts at 2,048 KiB, the default, and passes at 2,150 KiB, so it is green under the gate's 8 MiB.

- 2026-12-24 (UX, landing PR 10701): **a second row, in editor-core, at the `ci` profile's opt levels and `RUST_MIN_STACK` unset.** `review_replay_switch_rows::a_dual_over_interval_stands_where_interval_stands` (slow set) aborts on the test's own thread at 1.5, 1.75 and 2 MiB on main `e8057299fb2`, and at 2 MiB with PR 10701, which passes it at 3 MiB. It is green where the 8 MiB is set. So a local run of the slow set needs the gate's `RUST_MIN_STACK=8388608` with every crate, and not only with `sweep`.
