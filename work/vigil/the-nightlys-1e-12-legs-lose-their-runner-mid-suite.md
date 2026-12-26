---
id: the-nightlys-1e-12-legs-lose-their-runner-mid-suite
kind: issue
title: A full-suite leg of the nightly loses its runner when one test outgrows it, at every eps
status: closed
opened: 2026-12-05
priority: P1
cost: M
branch: vigil/nightly-1e-12
pr: 9865
closed: 2026-12-25
---

A test that holds more memory than the hosted runner has (16 GB, and what
swap the leg adds) takes the runner with it: the leg ends "received a
shutdown signal" or "lost communication with the server", writes no junit
report, and in the second case keeps no log. Every test of that leg goes
unreported, 5,000 at 1e-12 and 25,000 at 1e-6.

It is not a 1e-12 matter, and it is not a crowd of large rows starting
together. It is a few runaway rows, in whichever leg holds them.

## Measured: scheduled nightlies 12-19 to 12-22

Runs 50448586029, 50585610945, 50735113468, 50980679397. Each cell is how
the leg ended, then the least memory available and the most swap in use
that its sampler printed. `all` is every test reported, `budget` is
stopped at 105 minutes, `lost` is no runner. The row beside this one,
`the-nightlys-eps-legs-stop-at-their-budget-on-a-slow-runner`, holds the
`budget` cells.

| leg | 12-19 | 12-20 | 12-21 | 12-22 |
|---|---|---|---|---|
| 1e-12 1of5 | all, 9.1 GB, 0 | all, 10.0 GB, 0 | budget, 9.0 GB, 0 | budget, 6.9 GB, 0 |
| 1e-12 2of5 | all, 12.3 GB, 0 | budget, 9.1 GB, 0 | budget, **0.8 GB, 13.2 GB** | budget, **0.8 GB, 13.9 GB** |
| 1e-12 3of5 | all, 12.3 GB, 0 | budget, 10.2 GB, 0 | all, 8.9 GB, 0 | all, 8.9 GB, 0 |
| 1e-12 4of5 | all, 8.9 GB, 0 | budget, 10.2 GB, 0 | **lost** at 25 min, 0.1 GB, 15.1 GB | **lost** at 72 min, no log |
| 1e-12 5of5 | all, 9.6 GB, 0 | all, 9.7 GB, 0 | budget, 10.1 GB, 0 | budget, 10.2 GB, 0 |
| default 1of3 | all, 9.9 GB, 0 | all, 9.7 GB, 0 | all, **0.2 GB, 13.7 GB** | **lost** at 83 min, no log |
| default 2of3 | all, 10.5 GB, 0 | all, 10.5 GB, 0 | all, 10.5 GB, 0 | budget, 10.4 GB, 0 |
| default 3of3 | all, 9.3 GB, 0 | all, 6.4 GB, 0 | **lost** at 17 min, 0.3 GB, 15.1 GB | **lost** at 59 min, no log |
| 1e-6 | budget, **0.1 GB, 15.4 GB** | budget, **0.1 GB, 15.4 GB** | **lost** at 60 min, no log | **lost** at 61 min, no log |

A leg without a runaway row never touches its swap. The rows running at
each low point, matched from the log's times to the sampler's process
sizes:

- `editor-core::all` `the_lanes_record_alike_at_the_nominal_interval::die_composed_tour`
  and `a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::die_composed_tour`.
  They held 4.5 to 5.8 GB and passed on 12-19 and 12-20. Since 12-21 they
  grow by about 1 GB a minute to 27 GB, and are killed at the 30-minute
  end. Five legs hold one: 1e-12 2of5 and 4of5, default 1of3 and 3of3, and
  1e-6, which holds both. Those five are every leg that lost its runner or
  ran near empty on 12-21 and 12-22.
- `editor-core::all a_fillets_spine_token_reads_alike_at_every_scalar`'s two
  slow rows, about 1 GB each on 12-19 and 12-20. On 12-21 one held over
  10 GB at 1e-12 and was not done at 1,380 s. They ran beside the first
  pair in both legs lost with a log on 12-21, which is why those two went
  at 17 and 25 minutes. Both pairs are filed on GREEN as
  `main-red-the-composed-tour-interval-rows-outgrow-a-hosted-runner`.
- `sweep::all` `a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form`
  at 1e-6, 14 GB resident with all 15.4 GB of swap in use, on 12-19 and
  12-20. It passes at 1e-6 on main `a8c8205d46` (12-22, 13 s).

The 12-22 losses kept no log, so which rows were running there is inferred
from what those shards held the night before.

From 11-28 to 12-07 the legs had three shards and only the image's 3 GB of
swap, and died beside multi-GB `sweep` and `mesh` rows starting together.
Since then those rows have not brought a leg under 6.4 GB available.

## The fix

The leg's suite runs in a cgroup with `memory.max` 12 GB, and the leg adds
20 GB of swap (12 before). Past 12 GB the suite pages itself out while the
runner's agent keeps about 4 GB. With the swap full too, at 35 GB in all,
the kernel kills the largest process in the cgroup, so a runaway row ends
as one named red row (`process aborted with signal 9`) and the leg goes on.
The step prints the cgroup's `memory.events` and peaks, and an `::error`
when anything was killed. If the cgroup cannot be set up the leg runs
uncapped, with a warning.

There is no `memory.high`, which the build job's cgroup (PR 9593) has. Once
swap is full, `memory.high` puts each allocating task to sleep by the
square of the overage (`calculate_high_delay` in the kernel's
`mm/memcontrol.c`): 0.4 s for each 256 KB at 1 GB over 12 GB. The runaway
row would then never reach `memory.max`, and the rows beside it would slow
into their 30-minute end.

A cap on how many large rows run at once (a nextest test group, or
`threads-required`) would not hold a leg here, since one row alone outgrows
the runner.

## What the next scheduled nights must read

Scheduled nightlies are the measurement; nothing here was dispatched.

- **Confirms:** no `full suite` leg ends "shutdown signal" or "lost
  communication"; `full suite coverage` says "no junit report" of none; in
  the five legs above the sampler's `avail` stays over about 1.5 GB while
  `swap` climbs. `oom_kill` over 0 confirms too, if the killed row is named
  in that leg's failing tests and the leg ran on. `max` over 0 says nothing
  by itself: page cache counts, and a leg unpacks about 7.4 GB of binaries.
- **What the cap costs an ordinary leg:** its `swap` stays at 0, and its
  suite takes no longer than on the earlier nights' runners (up to 1.7 times
  apart by themselves). The largest ordinary leg used about 9.5 GB, so it
  has about 2.5 GB before it pages.
- **Refutes:** a leg is lost with `avail` still over 1.5 GB in its last
  samples (then memory is not the cause); `oom_kill` takes a row that is
  not the runaway one; or a row that passed in under 25 minutes before
  times out beside a paging one (then the cap costs more than it keeps, and
  a smaller `memory.swap.max` that kills the runaway row sooner is the next
  lever).

Close this after three scheduled nights in a row with every leg's report.
If the runaway rows are fixed first, those nights no longer test the cap, and the `memory.events` line of a leg that reaches it is what to
wait for.

## Night 1 of 3: 2026-12-23 (run 51255719130, main `d35fffba5b`)

Confirms. No leg was lost, and `full suite coverage` reads all 25,517 tests
reported at every eps, for the first time since 12-19. The kernel killed six
tests in three legs, each named in its leg's failing list, and every such leg
ran on to its end:

| leg | killed | least available, most swap |
|---|---|---|
| default 3of3 | `a_fillets_spine_token…`'s two rows, `a_zero_width_replay…::die_composed_tour` | 1.6 GB, 23.6 GB |
| 1e-6 1of2 | `a_fillet_over_a_box_on_its_radius…`, `a_zero_width_replay…::die_composed_tour` | 3.0 GB, 23.2 GB |
| 1e-12 4of5 | `the_lanes_record_alike…::die_composed_tour` | 2.8 GB, 22.3 GB |

Three more legs paged 15 to 20 GB and finished with no kill (default 1of3, 1e-6
2of2, 1e-12 2of5). The other four used only the image's own 2 GB of swap.

## Night 2 of 3: 2026-12-24 (run 51517239357, main `b5f71c32d3`)

Confirms, and no longer tests the cap much. All ten legs reported all 27,068
tests, none was killed, and none used swap. Two legs met the 12 GB cap and gave
back page cache (default 3of3, 1e-6 2of2). The rows that grew past it on night 1
are fixed or gone.

## Night 3 of 3: 2026-12-25 (run 51731502766, main `977a256b55`)

Confirms, and tested the cap again. All ten legs reported, and each row's legs
add up to the 29,784 tests listed. No test was killed for memory. Four legs met
the 12 GB cap; the largest paged 11.8 and 12.9 GB (1e-6 2of2, default 3of3) and
ended in 80 and 84 minutes. Rows of `vessel` and `die_composed_tour` that had
passed in 1 to 22 minutes ran to their 30-minute end beside the paging, but they
did so too in legs that used no swap, so the cap is not the cause (GREEN holds
`vessel`'s: `main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear`).
Closed.

`full suite coverage` was red that night for two reasons that are not legs: the
least-eps artifacts had a new name that the list it was told did not carry
(mended on main since), and nextest's setup script, new on 12-24, is a
`testcase` in every leg's report. PR 11196 passes over it.
