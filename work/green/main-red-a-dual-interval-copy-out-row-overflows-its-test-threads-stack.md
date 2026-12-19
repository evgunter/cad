---
id: main-red-a-dual-interval-copy-out-row-overflows-its-test-threads-stack
kind: issue
title: Main red: sweep's review_copy_out_1::three_dual_interval_bodies_copy_out_to_their_interval_builds overflows the test thread's stack
status: open
opened: 2026-12-19
priority: P1
cost: M
---


Found by `boxfinish/two-doors` (PR 9104) when it ran its rows after merging main. The row is red at `origin/main` eb7d6574d6, measured in a clean worktree: `cargo nextest run -p sweep -E 'test(three_dual_interval_bodies_copy_out_to_their_interval_builds)'` aborts with `has overflowed its stack` (SIGABRT) in 0.7 s.

With `RUST_MIN_STACK=67108864` the same row passes in 2.0 s. So this is depth, not unbounded recursion: some path at `Dual<Interval>` in the debug test profile outgrew the default test-thread stack after `209bca61a4`. The row's file (`crates/sweep/tests/review_copy_out_1.rs`) is not in PR 9104's diff.
