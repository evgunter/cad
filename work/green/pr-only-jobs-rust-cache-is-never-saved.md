---
id: pr-only-jobs-rust-cache-is-never-saved
kind: issue
title: ci.yml's lint, topo-release, demos and tools jobs save their rust-cache only on main, where they never run, so every PR run compiles their dependencies cold
status: closed
opened: 2026-11-21
priority: P3
cost: E
closed: 2026-12-03
pr: 8103
---


## Found (GREEN PR-latency lane, 2026-11-21)

`ci.yml`'s `lint` (key `lint`), `topo-release` (`topo-release`), `demos` (`demos`) and `tools` (`tools`) jobs restore with `save-if: ${{ github.ref == 'refs/heads/main' }}`. None of them runs on a push to main (`cache-prime` is the only job a main push runs), so their keys are never written: the actions cache holds no `v0-rust-{lint,topo-release,demos,tools}-*` entry, and the jobs' logs on 11-21 read `No cache found` (jobs 136904187370, 136907995748, 136951401840; demos 136-series, whose `ci-tour` build then takes 6m44s cold). `python` and `mesh-budget` were the same until `green/pr-latency-2` moved them onto `build-default`. `viewer` restores the nightly's `viewer-toolkit` key and is warm.

So every PR run of those four compiles its dependency graph from scratch, and the `rust-cache` step costs a lookup for nothing.

## Weigh before fixing

- Priming them means building each job's graph on main pushes (runner-minutes on every merge, in the same 20-job pool PRs queue for: `pr-runs-queue-behind-the-twenty-job-cap`).
- The actions cache is at its 10 GB limit (10.73 GB in 16 entries on 11-21), so a new key evicts another; the nightly's k-lint keys alone are 0.5–1.1 GB each.
- Cheaper where it fits: point a job at a key that already exists with the same `CARGO_*` env (as `python` and `mesh-budget` now restore `build-default`). `lint`'s clippy and rustdoc are check-mode and doc units, which no existing key holds.

## Closed (GREEN U29, `green/probe-workflow`, PR 8103, 2026-12-03)

`lint` was already primed by `cache-prime-lint`. ci.yml's new push-only matrix job `cache-prime-pr-only` primes the other three: `topo-release`, `demos` and `tools`.

- Each entry uses its job's key, its `workspaces` and its empty job env.
- It runs the job's own builds, and only when the key stored nothing.
- It sets `lookup-only: true`, so a hit downloads nothing.

**Cache limit, read on 12-03.** The cache held 10.31 GB in 44 entries.

- About 4.3 GB of that is dead: the `v0-rust-*` entries on the retired toolchain hash `81a06c42`, last accessed 11-27, plus old `tour-out`/`wild-out` entries.
- The three keys are about 1 GB together. `topo-release` is 145 MB; `demos` and `tools` are estimated, not measured.
- Eviction is least-recently-used, so the new keys displace dead entries and no hot ones.
