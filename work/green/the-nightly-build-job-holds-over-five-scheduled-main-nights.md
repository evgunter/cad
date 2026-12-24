---
id: the-nightly-build-job-holds-over-five-scheduled-main-nights
kind: issue
title: The nightly's full-suite build job has to stay green on five scheduled main nights after PR 7365 before its shutdown cause counts as gone
status: closed
opened: 2026-11-22
closed: 2026-12-24
priority: P2
cost: E
---


Filed by GREEN's `green/nightly-build` lane, from PR 7365's review.

## What

`the-nightlys-shared-build-job-dies-to-a-runner-shutdown-most-nights`
closed on PR 7365's change: swap, the leaf crates at opt 1, and the
scalpel in its own job. The evidence is one dispatched night (44989234943),
which `record` skips by design. Before the change the build job was
killed on four nights of seven (11-16, 11-18, 11-19, 11-22). At that
rate one clean night is luck about four times in ten.

No other signal will catch a returning kill. Every nightly since 11-08
concludes `failure` on main's own reds, so a killed build job does not
change the run's colour. And `full suite coverage` is skipped along with
the legs, so nothing distinct goes red.

## Done when

Five scheduled nightlies on main after PR 9593 merges (PR 7365 until 2026-12-18) each have
`full suite, build once` green at the step level (jobs API). If one is
killed instead (exit 143, or "lost communication"), reopen the shutdown
row with that job's id and the sampler's last lines, if its log survives.

## 2026-12-17

`full suite, build once` lost its runner at 92 minutes on the 12-17
scheduled nightly (49983283351, job 154069944819: "The hosted runner lost
communication with the server"), so no full-suite eps leg ran. It had
finished on each of the six nights before (12-11 to 12-16, after PR 8877).

## 2026-12-18

It lost its runner again on the 12-18 scheduled nightly (50231795263, job
154923965369, about 83 minutes into the build). The 12-16 build's sampler
shows why the earlier levers leave the agent exposed: from about 55 to 75
minutes in, `editor-core/all[test]` (8.7 GB), `sweep/all[test]` (4-7 GB)
and `editor_core[test]` (4-5 GB) overlap, available memory falls to
500 MB with 8-12 GB of swap in use, and reclaim takes the agent's pages
with theirs. PR 9593 runs the build in a cgroup of its own (`memory.high`
12 GiB, `memory.max` 14 GiB) and gives it 20 GB of swap. On dispatched
nightly 50394791717 the cgroup peaked at 12290 MB, the runner kept at least
2.8 GB available, swap peaked at 13.7 GB, and the build took 103 min. This
note stands in for reopening the shutdown row, since PR 9593 is the new
lever: "Done when" counts its five nights from the first scheduled night
after PR 9593 merges.

## Closed (2026-12-24, tracker clean-up): fixed

Its condition is met. PR 9593 merged on 2026-12-19, and `full suite, build once` succeeded on each of the next five scheduled nights, 12-19 to 12-23 (runs 50448586029, 50585610945, 50735113468, 50980679397, 51255719130; jobs API).
