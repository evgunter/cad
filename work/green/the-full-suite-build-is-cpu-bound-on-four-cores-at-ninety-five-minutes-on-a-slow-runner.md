---
id: the-full-suite-build-is-cpu-bound-on-four-cores-at-ninety-five-minutes-on-a-slow-runner
kind: issue
title: The nightly's full-suite build is CPU-bound on one 4-core runner, so a slow runner still takes 95 of its 120 minutes
status: open
opened: 2026-11-22
priority: P2
cost: M
pr: 8877
branch: green/nightly-build-timeout
---


Filed by GREEN's `green/nightly-build` lane (PR 7365), from the build
job of nightly 44989234943, job 137167113008, whose timings are in that
run's `full-suite-build-timings` artifact.

## What

PR 7365 added swap, moved viewer, pncad and pncad-py to opt-level 1 and
gave the topo scalpel its own job. On that run the job finished in 98
min, against 114-118 min before. Its build step still took 96 min:

- The units sum to 376 unit-minutes on 4 cores, so the build is limited
  by throughput (376 / 4 is about 94 min).
- The critical path takes about the same time: `editor-core` lib takes
  37 min at opt 2, then its `tests/all.rs` takes 52 min, ending at 95.4
  min.

On the faster runner of probe run 44976645461, the same configuration
built in 73 min. So on a slow runner the margin is about 22 min. That run
also restored no dependency cache, so a normal night is a little faster.

**Trend.** On slow runners `build and archive` took 89 min (11-07), 97
(11-13), then 100-105 (11-17 to 11-21), before this change took about 10
min off it. Runner speed confounds that series by up to 1.5x, so the rate
is between nothing and about 1 min a day. At the top of that range, 22
min lasts about three weeks.

**Band.** P2. A build-step timeout costs every eps leg its run, which is
the P1 harm of the shutdown row, so this cannot wait for the next charter.
But the runway is weeks, not days, and
`the-nightly-build-job-holds-over-five-scheduled-main-nights` (closed)
watched the build over five nights, 12-19 to 12-23, and it succeeded on each.
If a later night shows the margin under 10 min, raise this to P1.

## What would settle it

Either lever cuts the work on one runner, and each has a cost:

- Split the archive across two runners, for example kernel test binaries
  in one and editor-core and its dependents in the other. Each eps leg
  would then run two archives and report one junit, and
  `full-suite-coverage` would read both listings.
- Lower the opt-level of the editor-core integration binary. It runs
  16-29 test-minutes per leg, so this needs the legs' timings at opt 1
  first.

Weigh either against the runner-minutes a second build job costs.

## 2026-12-10 — P0: the job has not finished for three nights (PR 8877)

Raised to P0 by GREEN (the nightly's whole signal is gone): with no
archive, no eps leg, no `full suite coverage` and no `attribution` has
run since 12-07.

| nightly | head | `build and archive` | job |
|---|---|---|---|
| 47756289266 (12-07) | `059359cd12` | 98.4 min, green | 101 min |
| 47993928472 (12-08) | `cc5202b3e4` | cancelled at 120, still compiling (`geom`, `editor-core/all`) | 120 |
| 48236222323 (12-09) | `2acfd61461` | cargo `Finished` in 119m 17s, archived; job cancelled at 120 before the upload | 120 |
| 48479865826 (12-10) | `4b00dc40d1` | runner lost communication 86 min in; no log | 86 |

**Where the time went.** The sampler's per-process spans
(`scripts/ci-resource-sampler.sh`, one line a minute) put every heavy unit
about 1.27x slower on 12-08 and 12-09 than on 12-07: `editor_core` lib
33 → 42 min, `editor_core[test]` 30 → 38-41, `editor-core/all[test]` 56 →
63, `sweep/all[test]` 34 → 44-47, `topo[test]` 26 → 31-33, `topo` lib 9 →
13. Between the 12-07 and 12-08 heads `crates/editor-core` changed by 281
lines added and 190 removed, and from 12-08 to 12-09 four files changed
in `crates/`; the image (ubuntu-26.04 20261129.15.1), LLVM (23.1.5) and
the restored dependency cache (331 MB, partial) are the same on all
three. A uniform slowdown at a near-static head reads as runner speed,
not growth: 12-07's 98 min matches 11-22's 96 min on a slow runner, so
the build itself has barely grown in two weeks, and the 12-08/12-09
runners are slower than any this row measured before.

**12-10's lost runner.** That kind of loss keeps no log, so its cause is
not measured. The annotation names CPU or memory starvation, and the
sampler shows both pressures on every night read, green 12-07 included:
load 5-6 on 4 cores, available memory down to 0.7-0.8 GB (against 2.2 GB
on PR 7365's night), and 7.4-8.0 GB of the 15 GB swap in use. Nothing
there sets 12-10 apart, since its log is gone. Disk is not it: 60 GB
free at the end of the 12-08 build.

**The change (PR 8877).** `timeout-minutes` 120 → 200, about 1.65x
the slowest build read (a hosted job may run 360). The build runs under
`nice -n 10`, so the runner agent outranks rustc for the CPU, and the
agent's `Runner.Listener` and `Runner.Worker` get `oom_score_adj -1000`,
so an OOM kill lands on a rustc, with a log, rather than on the agent.
The second half is a cheap guard against an unmeasured cause, not a fix
of a measured one; `the-nightly-build-job-holds-over-five-scheduled-main-nights`
watched for a returning kill, saw none in five nights, and is closed.

**Not taken.** Splitting the archive across two runners (above) is the
structural lever, but it changes every leg and the coverage job and is not a one-night fix. The
proof of this change is the next scheduled nightly's `full suite, build
once` going green; once it does, this row's P0 harm is gone and what is
left is the original P2 (the build is CPU-bound on one runner), to be
re-banded rather than closed.

## Re-banded P2 (2026-12-17)

PR 8877's proof came in: `full suite, build once` finished on six
scheduled nights in a row, 12-11 through 12-16, in 98 to 136 minutes
against the 200-minute limit. Per the paragraph above, the P0 harm is gone
and the row returns to its original P2 (the build is CPU-bound on one
runner). On 12-17 (run 49983283351) the build lost its runner at 92
minutes, so no eps leg ran that night; that is recorded on
`the-nightly-build-job-holds-over-five-scheduled-main-nights`.

## 2026-12-18

The build step took 99, 95, 110, 133, 105 and 122 min on the scheduled
nightlies of 12-11 to 12-16 (and 137 on the 12-16 dispatch), against the
200-minute limit. The losses on 12-17 and 12-18 were memory, not time:
PR 9593 caps the build in its own cgroup (`memory.high` 12 GiB), and on
dispatched nightly 50394791717 the capped build took 103 min, so the cap
does not visibly slow it.

## 2026-12-26: a night three minutes from this row's P1, and the examples leave the build

The build step took 152, 122, 111 and 185 min on the nightlies of 12-23 to
12-26, and the last job ended at 187 of its 200. Its runner was slow from the
start: `topo`'s lib took 20 of the sampler's one-minute samples against 12 the
night before.

PR 11699 (VIGIL) takes work off it and moves the limit:

- The archive is built with `--tests`, so the workspace's 24 examples, at
  opt-level 2, are gone from it. They were 13 to 15% of the rustc processes
  sampled on those four nights. Side by side at one commit (run 51991841878, one run
  each, on two machines), the build took 162 min with them and 168 without. The
  second machine was slower: the 64 longest units that both built took 514
  unit-minutes on the first and 603 on the second. At one speed that is 162
  against 143. The examples were 86 unit-minutes. Both list the same 32,921
  tests.
- The limit goes from 200 to 240 minutes, so the title's 120 is two limits old.

The critical path is what is left, as before: `editor-core`'s lib, then its
`tests/all.rs`, which were compiling in 173 of that night's 185 samples.

## 2027-01-01: 214 minutes, and seven binaries go to opt-level 0

The build step took 128, 125, 150, 156, 179 and 214 min on the nightlies of
12-27 to 01-01, the last 26 minutes from its limit. The sampler read 472, 544,
566, 639 and 785 rustc-minutes on the last five, every large unit growing by
about the same share, and `crates/` barely moved on the last two nights. So
most of that is the runner's speed.

`speed/nightly-short-harnesses-at-opt-0` builds seven test binaries at
opt-level 0: 149 of those 785 minutes, for tests that take 2 minutes an eps
between them (`work/perf/log.md`, 2027-01-01, has the list and what it costs
them). It
should take about 35 minutes off a night like this one. The limit goes from 240
to 300.

What is left is the critical path again, `editor-core`'s lib and then its
`tests/all.rs`, with `sweep/all` and `topo` beside it. Those run for hours and
stay at opt 2, so the two levers above are still the ones for it.
