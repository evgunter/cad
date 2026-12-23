---
id: main-push-ci-dies-priming-the-build-cache-on-every-run-today
kind: issue
title: main's push CI dies in 'prime the build cache' to a runner shutdown on every run that finished today, so main has no push result
status: closed
opened: 2026-12-14
priority: P2
cost: M
closed: 2026-12-23
refs: [the-nightlys-shared-build-job-dies-to-a-runner-shutdown-most-nights, the-nightlys-1e-12-legs-lose-their-runner-mid-suite]
---


Filed by the SCALAR orchestrator, 2026-12-14, reading main's push runs for reds a merge could have left.

## Measured

Every `ci.yml` push run on main that finished on 2026-12-14 failed in one job, `prime the build cache`, at its step `build the dependency graph (only when the key stored nothing)`. The log ends `##[error]The runner has received a shutdown signal` and `exit code 143`. The other twelve of the last fifteen push runs were cancelled by the next push.

| run | main | job | ran | last compile line |
|---|---|---|---|---|
| 49257022134 | `60b1bd35595` | (not read) | 09:42 to 10:08 | (not read) |
| 49277363670 | `d13b87ef182` | 151611076318 | 11:37 to 12:00 | `Compiling pncad-py` at 11:49 |
| 49287718494 | `f4d321bcea4` | 151646884606 | 12:36 to 13:01 | `Compiling pncad-py` at 12:49 |
| 49297823502 | `15301738f4d` | 151682005942 | 13:31 to 13:47 | before `pncad-py`: the kill came 16 minutes in |

In the first three runs the kill lands about ten minutes after `Compiling pncad-py`, 23 to 25 minutes into the job. The fourth (added 14:06Z) died earlier, 16 minutes in, with the same error. That is the shape of the closed nightly row (`the-nightlys-shared-build-job-dies-to-a-runner-shutdown-most-nights`), whose measurement found two or three 5 to 6 GB rustc processes overlapping on a 16 GB runner.

## Why it matters

Main has had no completed push gate today, so a red a merge leaves shows up only at the nightly, and the nightly's own legs lose their runner too (`the-nightlys-1e-12-legs-lose-their-runner-mid-suite`). If the job is what saves the shared build cache for PR runs, a key that never saves sends every PR to a cold build. That was not measured: read the job's `cache` step on a run that gets past it.

## 2026-12-14 evening: PR slow-set jobs die the same way (EMBEDSMOOTH, PR 9264)

The `slow set` job on PR 9264 died with the same runner shutdown (exit
143) on three runs in a row. The cause is not a wider scope. All three
built the same command as the head before them, which built and ran:
`-p editor-core -p geom-brep -p sweep -p topo -p gate-features -p gate-features-app --lib --test all`.
All four restored `build-default` with `full match: false`.

| job | head | ran | last compile line | result |
|---|---|---|---|---|
| 151862703807 | `70eb8c0ec1` | 17:30 to 18:13 | `gate-features` at 17:46; build 22m06s | built; one known red |
| 152043145363 | `f073b582c5` | 21:36 to 21:48 | `Compiling pncad` at 21:44 | killed |
| 152054802055 | `e2b6f65ef2` | 21:53 to 22:06 | `Compiling pncad` at 22:02 | killed |

Other PRs in the same window:
- PR `embed/near-run`, job 152043111459, has a wider scope (adds `pncad`, `geom` and `geom-core`). It died the same way at 21:54, after `Compiling gate-features-app`.
- PR `heldrecords/glued-meet`, job 152027150325, has PR 9264's exact scope. It built in 22m43s between 21:15 and 21:40.

So it is intermittent, and it lands on the heaviest slow-set scopes while
`pncad` or `gate-features-app` compiles beside the big test binaries.
That is the memory shape the closed nightly row measured. `ci.yml`'s
`slow` job has no swap step; `nightly.yml`'s build jobs add 12 GB. Memory
was not measured on these runs.

## Closed (2026-12-23)

No push run of `ci.yml` had succeeded since 2026-12-13, and the last 199 that
finished were all cancelled by the next merge. The caches PR runs restore were
never saved: seven sampled `test` jobs of 12-22 and 12-23 all restored
`full match: false`.

Two causes, both removed:

- **Cancellation.** A push to main no longer cancels the one before it.
- **Memory.** The priming jobs compiled every workspace crate, which rust-cache
  drops from what it saves. `scripts/externals-only.sh` builds the external
  crates alone: 50 s for `build-default` on a 4-vCPU container, and 51 s for
  `lint`, after which the real commands compile no external.

The slow set's kills were a separate job's; it has had its swap file since.
