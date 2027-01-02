---
id: the-pr-gate-is-back-past-twenty-minutes-behind-the-kernel-shard-and-the-slow-set
kind: issue
title: A pull request's checks wait 26 minutes at the median again, behind the kernel tests and the slow set
status: open
opened: 2026-12-31
priority: P0
cost: M
branch: vigil/daily-1231
pr: 12405
---

The alarm's own number (`scripts/ci-busy.py latency --limit 20`) read 26.1
minutes at the median on 2026-12-31 18:27Z, p90 32.3, over 26 runs in 24 hours.
It was 16.5 on 12-29 and 19.6 on 12-30. Past 20 it is a P0 here, as in
`a-pr-gate-runs-twenty-minutes-before-any-queue`, which closed on 12-26.

## What ends a run

Twenty-four pull-request runs of `ci.yml` from 12-30 05:20Z, Actions jobs API.
A job waited about a minute for a runner, so none of this is queue.

| job | ends the run in | build, median (max) | tests, median (max) |
|---|---|---|---|
| `test (kernel)` | 10 | 690 s (887) | default ε 186 s (280), extra ε 196 s (368) |
| `slow set` | 10 | 557 s (1,002) | 400 s (2,109) |
| `lint` | 2 | | |
| `sym instrument`, `demos` | 1 each | | |

The sources of the kernel's crates grew by 16% from 12-26 to 12-30, and every
build with them. On most kernel diffs both jobs build geom-brep, topo and sweep
on one 4-core runner: four or five test binaries that wait for each other's
cores, and all their tests after.

The runners have room. In the busiest three hours of the day PR CI asked for 18
of the 40.

## What changed

Both are in `scripts/ci-filter.py`.

1. **The test job has a third shard, `sweep`**: sweep, the crates that depend on
   it outside `app`, and geom-brep's tests. `kernel` keeps topo and the crates
   below.
2. **A slow selection with 100 tests or more in one crate runs in parts**
   (`slow_parts`): two runners for each such crate, each running every other
   test, and one for all the rest. A smaller selection is one job, as before.

## Measured on hosted runners

Actions' runners come in several speeds, up to 1.5 times apart, so a pair is
read on one CPU where there is one.

The test job over `geom-brep`, `sweep`, `topo` and `test-utils`, seconds:

| CPU | scope | build | default ε | two extra ε | sum |
|---|---|---|---|---|---|
| EPYC 7763 | whole, as it was | 863 | 254 | 315 | 1,432 |
| | `kernel`: topo, test-utils | 567 | 98 | 203 | 868 |
| | `sweep`: geom-brep, sweep | 662 | 149 | 103 | 914 |
| Xeon 6975P-C | whole, as it was | 653 | 152 | 184 | 989 |

With geom-brep left in `kernel` the longer shard took 1,116 on the 7763, so its
tests moved. On one 4-core box the build alone is 717 whole.

The slow set's selections of four merged PRs, build and tests, seconds. The
whole is the PR's own run, as many as it had that day, at an earlier head than
the merge that the parts ran (339 tests for 12285's whole, 385 in its parts).
Entries count a test once for each time the slow set lists it:

| PR | entries selected | whole | longest part | parts |
|---|---|---|---|---|
| 12113 | 192 | 1,557 | 763 | geom-brep 465 and 763, the rest 438 |
| 12285 | 390 | 1,701 | 721 | geom-brep 338 and 672, topo 307 and 266, the rest 721 |
| 12221 | 588 | 1,080 and 1,645 | 651 | geom-brep 155 and 259, topo 420 and 338, the rest 651 |
| 12209 | 238 | 1,611 and 1,629 | 912 | geom-brep 780 and 391, the rest 912 |

geom-brep's parts build in one to two minutes. In the whole they waited for
sweep's, eight to ten.

## What it should come to

The 24 runs replayed, with each slow test's own time: 26.3 minutes at the median
to 18.3, 18.9 or 19.1, and p90 32.1 to 28.9. The three medians are for what was
not measured: 11 of the 24 ran all of geom-brep, sweep and topo, whose saving
the first table has, and the others are given the same saving, half of it where
two of the three ran, or none. So the margin under 20 is about a minute, and 8
to 10 of the 24 stay over it.

The slow set's runner minutes in them go from 443 to 744, about five hours a
day, and most kernel runs hold one more runner.

## Tried and dropped

- **Halving every large selection as it stands**, both halves building the same:
  21.7 where the parts by crate give 18.3, since each half still waits for
  sweep's build. In three, 19.6, for more runner minutes than by crate.
- **Two runners for the rest as well**, from 25 tests up: 17.7, for a tenth more
  runner minutes. Worth having if the margin goes.
- **topo's and geom-brep's unit-test harnesses at opt 1 in that job.** Each
  crate alone gains: topo's 131 tests took 374 s for 816, for 430 s of build and
  not 246. Beside sweep's build it loses: the same half of one selection, on one
  CPU, 953 s at opt 1 and 897 at opt 0. Every test binary at opt 1 cuts the
  tests by a tenth to a half, and takes the build from about 500 s to 900 or
  more.

## Left

In the replay `test (kernel)`, by its longer shard, still ends 8 to 11 of the 24
runs and the slow set 8 or 9, mostly by the part with sweep's tests. Then lint.
Two single tests take over nine minutes, and no split shortens them:

- `geom-brep::all pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`, 560 s;
- `topo tongue_rows::…::a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded`, 638 s at each scalar.

For the first three days the drift check's `sweep` job has only the readings of
runs after the merge, and `kernel` sets the older ones of sweep and geom-brep
aside, so a drift there waits for three new runs to be seen.

## Done when

A scheduled nightly whose 24 hours all follow the merge reads a median under 20
on a day with the usual load. Programs are stopped until Jan 3, and a day of a
few runs says nothing: at 21:40Z on 12-31 the alarm read 12.3 over 7.

Read since: 13.3 minutes over 16 runs in the nightly of 1-2, and by hand at
18:30Z that day, with programs running again and CI in busy mode, 16.4 over 64.
The next scheduled nightly is the first over such a day.
