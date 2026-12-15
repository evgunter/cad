---
id: probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes
kind: issue
title: Probe dispatches from two programs hold the runners, and PR gates queue for forty minutes
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [9312, 9329]
---


Filed by the TESSLANE orchestrator, 2026-12-15, from the Actions run list read by REST at 05:52Z. It is an observation of one hour, not a trace.

## What was seen

- **PR gates waiting.** `CI` on `tesslane/chord-lens-cut` at `24f45829cb` was created at 05:11:49Z; its `change filter` and `merge ref` ran at once and its thirteen gate jobs stayed queued until about 05:51Z, forty minutes. `CI` on `tesslane/one-exact-dyadic` at `12afa43384`, created 05:28:45Z, had every gate job queued at 05:52Z, twenty-four minutes on. Other programs' `CI`, `closure` and `merge ref` runs were queued beside them (fifteen `CI` runs and nineteen `merge ref` runs in the queued list).
- **What was running.** Ten `probe` runs, each a `workflow_dispatch` on its own branch: three of `heldrecords/*` created between 03:22Z and 04:01Z, so two to two and a half hours old, and seven of `embedwalk/lune-meridian-probe-*` created between 04:56Z and 05:42Z. Beside them four `CI` runs and five `closure` runs.
- **What was queued behind them.** Eighteen more `probe` runs: nine `embedwalk/lune-meridian-probe-*` created between 05:41:55Z and 05:42:13Z, `embedwalk/umbrella3-probe-dist` at 05:47Z, six `heldrecords/edge-copies-measure-*` created at 05:48Z, and two `embedwalk/thin-torus-*` whose creation time reads 19:28.

`probe.yml`'s concurrency group is the workflow and the ref, so one branch holds one probe at a time and a batch of probes on a branch each does not cancel or wait for one another. `docs/prompts/implementer-discipline.md` sends a lane to `probe.yml` in place of a `ci.yml` dispatch because it is one job and not eight of the account's twenty; a batch of fifteen is fifteen.

## Why it matters

`memories/orchestration-model.md` sets the bar at fifteen minutes for a PR's CI and says time queued for a runner is a finding of its own. `work/README.md` makes PR CI slower than the nightly's latency alarm P0; whether the alarm (`ci-latency` in `nightly.yml`) fires on tonight's median is not read here, and if it does this row is that work.

## Not known

- Whether the long-running probes are slow by nature (a slow set at ε 1e-12) or stuck.
- Whether a PR's gate should outrank a dispatched probe, and what GitHub offers for that on one account-wide pool (a concurrency group across probe runs, a cap on probes in flight, a separate runner pool).
- How often this happens: one reading, on one night with two programs measuring at once.
