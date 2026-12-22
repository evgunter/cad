---
id: probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes
kind: issue
title: Probe dispatches from two programs hold the runners, and PR gates queue for forty minutes
status: closed
opened: 2026-12-15
priority: P0
cost: M
refs: [9312, 9329]
closed: 2026-12-22
branch: ciw/probe-slots
---


Filed by the TESSLANE orchestrator, 2026-12-15, from the Actions run list read by REST at 05:52Z. It is an observation of one hour, not a trace.

## What was seen

- **PR gates waiting.** `CI` on `tesslane/chord-lens-cut` at `24f45829cb` was created at 05:11:49Z; its `change filter` and `merge ref` ran at once and its thirteen gate jobs stayed queued until about 05:51Z, forty minutes. `CI` on `tesslane/one-exact-dyadic` at `12afa43384`, created 05:28:45Z, had every gate job queued at 05:52Z, twenty-four minutes on. Other programs' `CI`, `closure` and `merge ref` runs were queued beside them (fifteen `CI` runs and nineteen `merge ref` runs in the queued list).
- **What was running.** Ten `probe` runs, each a `workflow_dispatch` on its own branch: three of `heldrecords/*` created between 03:22Z and 04:01Z, so two to two and a half hours old, and seven of `embedwalk/lune-meridian-probe-*` created between 04:56Z and 05:42Z. Beside them four `CI` runs and five `closure` runs.
- **What was queued behind them.** Eighteen more `probe` runs: nine `embedwalk/lune-meridian-probe-*` created between 05:41:55Z and 05:42:13Z, `embedwalk/umbrella3-probe-dist` at 05:47Z, six `heldrecords/edge-copies-measure-*` created at 05:48Z, and two `embedwalk/thin-torus-*` whose creation time reads 19:28.

`probe.yml`'s concurrency group is the workflow and the ref, so one branch holds one probe at a time and a batch of probes on a branch each does not cancel or wait for one another. `docs/prompts/implementer-discipline.md` sends a lane to `probe.yml` in place of a `ci.yml` dispatch because it is one job and not eight of the account's twenty; a batch of fifteen is fifteen.

## A second reading, seventy-five minutes on (2026-12-15 07:16Z)

Read from the runs list by the TESSLANE orchestrator. The same two programs still hold the pool, with new batches.

- Running: eight `probe` runs, six on `heldrecords/*` and two on `embedwalk/*`. Five of them started before 05:49Z and had run for about ninety minutes: `embedwalk/lune-meridian-probe-head-sweep` (05:41:58Z) and `heldrecords/edge-copies-measure-{topo,sweep,ec}-d` (05:48:09Z to 05:48:14Z). Three `heldrecords/antipode-probe-*` started between 06:40Z and 06:54Z and `embedwalk/lune-meridian-probe-final-12` at 06:47Z. Eight more `probe` runs were queued.
- Beside them: two `CI` runs running and twenty-six queued or part-run, twenty-seven `merge ref` runs queued, and a `nightly` running.
- `CI` on `tesslane/one-exact-dyadic` at `9490e5fa58` was created at 06:17:26Z. At 07:16Z, an hour on, two of its gate jobs were running and ten were queued, `test (kernel)` and `lint` among them.
- `CI` on `tesslane/ev-rim-chord-fold` at `94872fec08` was created at 05:59:22Z. Its first gate job started at 06:08Z, `lint` got a runner at 06:54:01Z, and its last job finished at 07:07:14Z: sixty-eight minutes for a run whose longest job ran thirty minutes.

So the first reading was not one bad half hour, and the first of this row's unknowns has part of an answer: the probes that started at 05:41Z and 05:48Z are long by themselves, ninety minutes and still running.

## A third reading (2026-12-22 20:58Z, UX orchestrator), and the band

Read from the Actions API.

- **Running:** 21 `probe` runs held a runner each: ten on `embedwalk/*`,
  five on `embedgate/*`, three on `splice/*`, two on `embedsmooth/*` and
  one on `oneround/*`. Ten more were queued. Six were opened up: each was
  in its test step, on a whole `topo` or `sweep` suite, and the two oldest
  had started at 19:39Z.
- **Waiting:** 100 runs were queued in all. Of 24 unfinished pull-request
  `CI` runs, the oldest was 83 minutes old, and several had not started
  their first job (`change filter`), which is seconds of work.
- **The alarm:** the nightly's `PR CI latency (alarm)` failed on each of
  its last five runs (2026-12-18 21:45Z to 2026-12-22). The last three
  medians were 25.6, 21.7 and 20.7 minutes against its limit of 20.

So this is P0 by `work/README.md`: pull-request CI is slower than its
alarm. GREEN's `pr-runs-queue-behind-the-twenty-job-cap` holds the same
queue seen from the cap's side.

## Why it matters

`memories/orchestration-model.md` sets the bar at fifteen minutes for a PR's CI and says time queued for a runner is a finding of its own. `work/README.md` makes PR CI slower than the nightly's latency alarm P0; whether the alarm (`ci-latency` in `nightly.yml`) fires on tonight's median is not read here, and if it does this row is that work.

## Not known

- Whether the long-running probes are slow by nature (a slow set at ε 1e-12) or stuck.
- Whether a PR's gate should outrank a dispatched probe, and what GitHub offers for that on one account-wide pool (a concurrency group across probe runs, a cap on probes in flight, a separate runner pool).
- How often this happens: one reading, on one night with two programs measuring at once.

## Closed (PERF's daily speed job, 2026-12-22)

`probe.yml`'s job takes one of ten slots shared by every branch, so at most
ten probes hold or wait for a runner at once and the rest wait on the slots.
`queue: max` keeps every waiting probe (GitHub's default keeps one per group
and cancels the others). The cost: a slot can sit idle while another has a
queue, a burst of probes finishes later, and a branch gets the cap only once
it has merged a main that holds it, because a dispatch reads the ref's own
copy of the workflow.

Measured from the Actions jobs API, runs created 2026-12-22 20:04Z to
23:08Z (720 jobs that got a runner):

| workflow | runner-minutes | share | jobs | wait for a runner, median / p90 (min) |
|---|---|---|---|---|
| probe | 2855 | 46% | 107 | 20 / 47 |
| CI | 2354 | 38% | 261 | 34 / 66 |
| closure | 935 | 15% | 78 | 18 / 44 |
| work-status, merge ref | 54 | 1% | 274 | |

Jobs executing at once, sampled every ten minutes from 20:30Z to 23:00Z: 28
to 40, and 38 to 40 from 21:40Z on, so the account's ceiling reads 40.
Probes held 11 to 23 of them.

The unknowns above:

- **Slow or stuck.** Mostly slow. Of the 107 probes, 17 ran an hour or
  more; 9 of those had finished by themselves, in 65 to 97 minutes. The
  other 8 were still running at the read, the longest at 174 minutes
  against the job's 180-minute timeout; whether any of those was stuck was
  not read.
- **Whether a gate outranks a probe.** GitHub offers no priority inside one
  runner pool; a concurrency group shared by the probe runs is the cap it
  does offer, and this is that.
- **How often.** Not known beyond the readings on this row and the alarm's
  five red nights.

Whether this alone brings the median PR run back under the alarm's 20
minutes is not known: `closure` and `CI` itself share the same pool. The next
nightly's alarm reads it, and GREEN's
`pr-runs-queue-behind-the-twenty-job-cap` holds the queue.
