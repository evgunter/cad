---
id: closure-runs-hold-a-third-of-the-runners-while-the-gates-queue
kind: issue
title: closure runs, which no merge waits for, hold a third of the runners while PR gates queue
status: dispatched
opened: 2026-12-23
priority: P0
cost: M
branch: vigil/closure-slots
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
