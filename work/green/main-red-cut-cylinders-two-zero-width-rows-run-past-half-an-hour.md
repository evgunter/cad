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

Each costs the shard half an hour and says nothing there. **Given the time, both pass**: main at `13a85d357f7`, default ε, opt-level 1 for the libraries and the test crate alike, each alone on a hosted runner with swap added (2026-12-27):

| row | run | time | memory, resident and swap |
|---|---|---|---|
| `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder` | 52168439670 | 7,341 s | 5 GiB at 15 min, 13 at 45, 28 at the end |
| `a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::cut_cylinder` | 52168442843 | 11,214 s | 6 GiB at 15 min, 15 at 45, 28 from 90 on |

So the two lanes do record alike on this body, and what is red is the cost. Of the memory, up to 16 GiB was in swap, which slows a run by an amount nobody has measured, so the times are not the rows' own. The lanes row took 2,446 s on PR 8459's hosted run (2026-12-20): it takes three times that now, and what of the growth is swapping and what is more work is not read. Both rows in one job (run 52134332557) lost the runner 72 minutes in, with no log; memory is the likely cause.

`work/green/the-lanes-files-cut-cylinder-row-holds-any-pr-that-edits-it-forty-one-minutes.md` says where the time went at 41 minutes and what would shorten it. What holds the 28 GiB is not looked for.
