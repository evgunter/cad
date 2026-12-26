---
id: closure-runs-hold-a-third-of-the-runners-while-the-gates-queue
kind: issue
title: closure runs, which no merge waits for, hold a third of the runners while PR gates queue
status: closed
opened: 2026-12-23
priority: P0
cost: M
branch: vigil/closure-slots
pr: 9864
closed: 2026-12-26
---


`.github/workflows/closure.yml` tests the crates that depend on the ones a PR
touches, outside the gate: `docs/prompts/implementer-discipline.md` tells a
lane not to wait for it. It runs on every push to a ready PR and draws on the
same pool of runners as `CI`, which every merge does wait for.

Read from the Actions API at 2026-12-23 02:04Z: 39 jobs running, of which 13
`probe`, 12 `closure`, 11 `CI`, and the rest tracker and merge-ref jobs.
Queued: 128 `CI` jobs (the oldest run created 23:27Z, over two and a half
hours before), 28 `closure`, 25 `probe`. PR 9834 counted `closure` at 15% of
runner-minutes from 20:04Z to 23:08Z the evening before.

PR 9834 caps the probes at fifteen runners. This row is the same question for
`closure`: whether a PR's gate should outrank it, and what brings the nightly's
`PR CI latency (alarm)` back under its limit once both are in. The band is the
alarm's (`work/README.md`, P0): it has failed on every scheduled nightly from
2026-12-20 to 12-22. The P0
`probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes`
closes on the same alarm, and GREEN's `pr-runs-queue-behind-the-twenty-job-cap`
holds the queue seen from the cap's side.

## Measured (Actions jobs API, 2026-12-22 17:00Z to 12-23 02:12Z)

The pool is full (39.5 jobs at once on average) from 20:00Z on.

| workflow | runner-minutes | share | jobs started | wait, median / p90 (min) |
|---|---|---|---|---|
| `probe` | 7,404 | 43% | 257 | 27 / 50 |
| `CI`, pull requests | 6,774 | 39% | 704 | 33 / 68 |
| `closure` | 2,765 | 16% | 197 | 27 / 52 |
| `merge ref` | 64 | 0.4% | 604 | 24 / 49 |
| `work-status` | 65 | 0.4% | 47 | 46 / 71 |

Where the closure minutes went, by what became of the head (these three add
up): 53% to a head a later push replaced (19 points of it in runs the push
cancelled), 26% to a head that merged, 21% to the newest head of a PR still
open. Read other ways: 10% went to heads whose gate was red, and 10% to runs
that started after their PR had merged.

By job, `CI`'s largest are the slow set (about 1,300 minutes), lint (1,000),
`test (kernel)` (1,000), and the tour walk and `sym instrument` (500 and 350).

## Replayed

Every job created from 12-22 02:00Z is put back through one pool of 40 with its
real creation time and duration; the numbers are for runs created 20:00Z to
01:45Z, averaged over eight seeds. Minutes, median / p90.

| | CI job wait | CI run, created to done | closure done, after its push | closure done, after its merge |
|---|---|---|---|---|
| today | 43 / 59 | 176 / 211 | 57 / 85 | 33 / 68 |
| probes capped (PR 9834) | 20 / 35 | 98 / 148 | 33 / 60 | 13 / 48 |
| closure at ten slots, probes not capped | 35 / 50 | 147 / 178 | 208 / 320 | 124 / 303 |
| **both, closure at ten slots** | 17 / 31 | 87 / 129 | 104 / 220 | 59 / 194 |
| both, closure at five | 15 / 28 | 79 / 118 | 290 / 375 | 170 / 369 |
| both, closure at two | 13 / 26 | 73 / 112 | 604 / 956 | 479 / 876 |
| probes capped, closure only once the gate is done or the PR merges | 17 / 31 | 85 / 128 | 109 / 172 | 15 / 46 |
| probes capped, no closure at all | 12 / 25 | 70 / 110 | | |

What the replay assumes: runners go out oldest first, blurred by up to 25
minutes, which is about how far the real order strays (strict order gives the
same ranking). Pushes, merges and cancels stay at their real times, so nobody
pushes or merges sooner because the queue is shorter. A job that never got a
runner takes the duration of a finished job of the same name, from its own
branch where there is one, and a run cancelled before its `change filter`
takes the job list of another run. No new work arrives after the window. A
slot is held from when a job starts to wait for a runner. It reads the real
median wait (42) as 43; the real median CI run (129) is lower than its 176
because only 27 of those runs had finished when it was read. Differences
under about 4 minutes between two rows of the CI run column are noise.

## The choice

`closure.yml`'s test job takes one of ten shared slots, the way PR 9834's quick
probes do. So closure's share does move the CI wait, but less than the
probes': the cap takes about 11 minutes off a CI run where removing closure
altogether would take 28. Five slots buy another 8 minutes and make the median closure
result take nearly five hours; ten keep it under two.

- Closure runs for every head it runs for today unless a push replaces it
  first, and that push cancels it as today. A merge or a close cancels nothing.
- The longest replayed queue on one slot is 17, against GitHub's 100; past
  100 GitHub cancels the newcomer. Its 24-hour queue limit is documented for
  self-hosted runners only, and the longest replayed delay is about five
  hours.
- A run that starts long after its merge still finds its test merge: GitHub
  drops `refs/pull/N/merge` at the merge, but serves the commit by its hash,
  checked on eight closed PRs up to thirteen days old.
- `report` takes no slot, so it cannot wait on the tests' queue.
- Starting closure only after the gate does as much for the CI wait and
  reports sooner after a merge. It needs a `workflow_run` trigger as well as a
  merge trigger (most merged heads this evening had their `CI` run cancelled
  by the merge), it would lose the test merge the event pins, and its check
  would no longer show on the PR. Not taken for that.

`merge ref` is not a lever: dropping all of its jobs from the replay moves no
column by more than the noise. Its jobs are many and short, and what a
`change filter` waits for is minutes ahead of it, not jobs.

## What is left, and the next lever

With both caps about 40% of the median CI job wait and half of the p90
remain on an evening like this one. **The alarm does not go green on the caps
alone.** Over the 24 hours to 01:45Z the replayed median CI run is 70 minutes
today, 66 with both caps and 21 with unlimited runners, against the limit of
20; the 102 runs that did finish in those hours took a median 19.8 minutes of
running time (`change filter` plus the longest job), queue taken out.

Next by size, each replayed on top of both caps (busy evening, CI run median):

1. **CI runs a later push replaces.** 48% of pull-request CI's minutes (3,251,
   19% of the whole pool) went to runs that a push then cancelled. Without
   them the median wait is 0 and a CI run takes 28 minutes, not 87; over the
   24 hours, 22. That is an upper bound, because a push can only be known to be
   replaced once the next one arrives. No workflow change here attempts it.
2. The probes that are left (-31 minutes if there were none).
3. The tour walk, tour + wild and `sym instrument` jobs together (-22), or the
   slow-set job (-19). These also shorten the running time the alarm reads.

## Done when

The nightly's `PR CI latency (alarm)` is green on a scheduled run after this and
PR 9834 have merged. The replay says that needs item 1 above, or shorter gate
jobs, as well.

## Read again: 2026-12-23 13:46Z

By the alarm's own rule (the last 24 hours' finished PR runs of `ci.yml`, queue
included): median 10.1 minutes, p90 43.6, 357 runs; over the last four hours
6.2 and 25.7. A PR job waited 1 minute at the median over the last two. Merged
by then: the probe and closure caps (9834, 9864), a day of busy mode, PRs 9985
and 10037; not yet 9964. It closes when the scheduled nightly's alarm is green.

## Corrected: 2026-12-24

The alarm was green on 12-24, at 5.5 minutes, and does not close this row. It
counted the runs of draft PRs, which end in a minute having run nothing, and it
read only the newest 1,000 runs, about nine hours. The figure above has the
same faults. Runs that did work, minutes from creation to their last update:

| window | median | p90 | runs |
|---|---|---|---|
| the 24 hours to 12-23 13:46Z | 42.6 | | |
| the 24 hours before the 12-24 nightly | 28.3 | | 300 |
| 12-24 00:00Z to 18:25Z | 22.1 | 56.7 | 281 |
| 12-25 00:30Z to 18:25Z | 16.3 | 26.1 | 145 |

PR 10839 mends both: `scripts/ci-busy.py latency --limit 20` gives the figure at
any time. The first night to go by is one whose 24 hours all follow its merge,
since earlier drafts carry no label. The last window is that day's, short of
its first hours, and a quiet one: half the runs of the window above.

## Closed: 2026-12-26

The scheduled nightly's alarm (run 51902506956) read 16.4 minutes at the median,
p90 32.5, over 199 runs that did work in 24 hours, every draft in them labelled
and left out. That is under its 20. The 24 hours to 12-26 18:28Z, a busier day,
read 19.3 (p90 53.3, 288 runs), so the margin is thin: the alarm says when it is
gone, and the repo's own 15-minute bar is not met by this.
