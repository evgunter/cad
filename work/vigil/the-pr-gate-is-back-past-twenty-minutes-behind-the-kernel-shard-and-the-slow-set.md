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
| `test (kernel)` | 10 | 648 s (887) | default ε 175 s (1,451), extra ε 192 s (368) |
| `slow set` | 10 | 510 s (1,035) | 397 s (2,109) |
| `lint` | 2 | | |
| `sym instrument`, `demos` | 1 each | | |

The kernel's sources grew by about a fifth in the four days before, and every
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
whole is the PR's own run, as many as it had that day:

| PR | tests selected | whole | longest part | parts |
|---|---|---|---|---|
| 12113 | 192 | 1,557 | 763 | geom-brep 465 and 763, the rest 438 |
| 12285 | 390 | 1,701 | 721 | geom-brep 338 and 672, topo 307 and 266, the rest 721 |
| 12221 | 588 | 1,080 and 1,645 | 651 | geom-brep 155 and 259, topo 420 and 338, the rest 651 |
| 12209 | 238 | 1,611 and 1,629 | 912 | geom-brep 780 and 391, the rest 912 |

geom-brep's parts build in one to two minutes. In the whole they waited for
sweep's, eight to ten.

## What it should come to

The 24 runs replayed with those ratios and each slow test's own time: 26.3
minutes at the median to 18.3, p90 32.1 to 28.9. The slow set's runner minutes
in them go from 443 to 744, about five hours a day, and each kernel run holds
one more runner.

## Tried and dropped

- **Halving every large selection as it stands**, both halves building the same:
  21.1 in the same replay, since each half still waits for sweep's build. In
  three, 19.6 for more runner minutes than by crate.
- **topo's and geom-brep's unit-test harnesses at opt 1 in that job.** Each
  crate alone gains: topo's 131 tests took 374 s for 816, for 430 s of build and
  not 246. Beside sweep's build it loses: the same half of one selection, on one
  CPU, 953 s at opt 1 and 897 at opt 0. Every test binary at opt 1 halves the
  tests and takes the build from about 500 s to 900 or more.

## Left

What ends a run after this is the slow set's part with sweep's tests, lint, and
a few single tests of five to sixteen minutes, which no split shortens:

- `geom-brep::all pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`, 560 s;
- `topo tongue_rows::…::a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded`, 638 s at each scalar;
- `topo boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`, 957 s.

## Done when

A scheduled nightly whose 24 hours all follow the merge reads a median under 20
on a day with the usual load. Programs are stopped until Jan 3, and a day of a
few runs says nothing: at 21:40Z on 12-31 the alarm read 12.3 over 7.
