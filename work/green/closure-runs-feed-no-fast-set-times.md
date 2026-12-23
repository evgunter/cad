---
id: closure-runs-feed-no-fast-set-times
kind: issue
title: closure.yml uploads no fast-set-times artifact, so the drift check reads non-seed crates only when a PR seeds them
status: open
opened: 2026-12-05
priority: P4
cost: E
---


`scripts/fast-set-drift.py` reads the `fast-set-times-<shard>` artifacts
ci.yml's test job uploads. Since the gate tests only the seeds
(`tiered-closure-gate`), a crate's fast-set times reach the drift check
only from PRs that seed it; `closure.yml` runs the rest of the closure
and uploads nothing. The nightly still times everything.

Done when `closure.yml` saves its default-eps times under a name the
drift check reads (it runs one job over both shards' packages, so the
artifact has to say which shard each test belongs to), or the drift
check is shown not to need them.
