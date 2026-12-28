---
id: main-red-cut-cylinders-two-zero-width-rows-run-past-half-an-hour
kind: issue
title: Main red: cut_cylinder's two zero-width rows run past the half hour a slow test has
status: open
opened: 2026-12-24
priority: P3
---

Two slow rows of `editor-core` are stopped at 1800 s, the most that `.config/nextest-nightly.toml` gives a test, in main's nightly 51517239357 (main at `b5f71c32d3`, default ε, shard 3 of 3):

- `a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::cut_cylinder`. Stopped at 1800 s on main at `26b314e1b8` too, on a cloud session's machine.
- `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`.

So neither says whether the two lanes record alike on this body, and each costs the shard half an hour. The second took 2,446 s on PR 8459's hosted run, which is over the limit already: `work/green/the-lanes-files-cut-cylinder-row-holds-any-pr-that-edits-it-forty-one-minutes.md` says where the time goes and what would shorten it.
