---
id: a-pr-gate-runs-twenty-minutes-before-any-queue
kind: issue
title: A PR's gate takes twenty minutes of running time with no queue at all, so the latency alarm cannot be reliably green
opened: 2026-12-23
status: closed
priority: P0
cost: H
branch: vigil/gate-long-pole
pr: 9964
closed: 2026-12-26
---

The nightly's `PR CI latency (alarm)` reads the median wall-clock of a day's
pull-request runs of `ci.yml`, queue included, against 20 minutes. This row is
the half that is not queue. It is P0 because the alarm's own number is
(`work/README.md`): with every runner free, the median run still took longer
than the alarm allows.

## Measured (Actions jobs API)

1,503 pull-request runs created 2026-12-19 to 12-23 04:20Z; the 556 that ended
in success or failure are the ones the alarm counts. Running time is `change
filter`, plus the longest job, plus `gate ok`, with no wait for a runner.

**Median 20.7 minutes, p75 28.0. 76% of runs are over the 15-minute bar.** By
day: 23.9, 20.9, 19.9, 20.3. The 443 runs that test anything: 22.1.

| job | longest in | ran in | median / p90 (min) | median run if it were cut to the next longest | share of runner minutes |
|---|---|---|---|---|---|
| `lint` | 169 | 524 | 13.6 / 18.9 | 19.7 | 14% |
| `test (kernel)` | 147 | 429 | 17.4 / 25.2 | 19.1 | 18% |
| `slow set` | 122 | 433 | 14.4 / 40.6 | 19.6 | 20% |
| tour walk at 1e-12 | 31 | 66 | 30.5 / 41.6 | 20.6 | 5% |
| `sym instrument` | 25 | 83 | 22.1 / 45.6 | 20.4 | 5% |
| `corrupt input` | 10 | 352 | 12.7 / 15.7 | 20.7 | 10% |
| `test (app)` | 9 | 193 | 14.6 / 20.9 | 20.7 | 7% |
| demos, viewer, mesh budget | 9 | | | 20.7 | 14% |
| `change filter` | every run waits for it | 558 | 1.7 / 2.1 | 18.9 without it | 3% |

(The minutes count cancelled runs too: 59,500 in all.) No one job is the pole:
three trade places, and none of them alone brings the median far under 20.

Where those jobs' time goes, median minutes of a step: `test (kernel)` builds
for 12.4 and runs tests for 1.9 and 2.4 (default and extra ε); `slow set`
builds for 11.3 and tests for 1.2; `lint`, on a diff with code, is clippy 6.6,
rustdoc 4.2, gates 3.2, rustfmt 0.7. Checkout, toolchain, cache and nextest are
0.7 together. `change filter` is a full clone, 1.2, and the classification, 0.5.

## What was done twice

This row's PR (9964) cuts:

1. **The full clone.** `change filter` fetched every file of every commit to
   read a few commits' files. It fetches the commits alone now (`filter:
   tree:0`) and git gets the rest when a command reads it. The classification
   gives the same answer in both clones.
2. **The classification** lexed all 3,900 Rust files, one character at a time
   and twice each, to find the few that compile in a Markdown page. It lexes
   only files that spell an include macro, and copies the text between two
   quotes or comments whole. The view is byte for byte the old one on every
   file in the tree and on 600,000 random fragments, and the output is the same
   for ten merged diffs.
3. **clippy** checked the scope four times, once for each of four argument
   lists. The gating pass repeated every test target only to say what the
   forced pass had said; one library pass differed from the first in its
   arguments alone, and is a replay of cargo's cache now; the two that are left
   are one chain of crates each, and run side by side.
4. **rustdoc** checked the workspace twice, and the viewer's graph twice again,
   because examples turn on dev-dependencies. Examples go with the libraries.
5. **rustfmt** formatted the tree on one core, and uses four.
6. **`sym instrument`** built all of editor-core's tests from nothing, on a
   cache key no run of main ever saved, with the link-time pass the test job
   turned off. It takes the test job's build and one test target.

PRs 9985 and 10037 landed the rest of what this row had found, in another form,
while 9964 was in review: no line tables in a build whose linker strips them,
and a priming job on main that builds third-party crates alone and is not
cancelled. 9985 also builds topo's unit-test harness at opt-level 0.

## Read on hosted runners

Four runs of a diff that selects the whole workspace: one of PR 9985
(51296611728), which has none of the six, and three of 9964 (51294426274,
51325647628 and 51333680533). `gates` is the same work in all four, so 9964's
runners were the faster, by 27%, 20% and 17%; the last column takes that out.

| step | 9985 | 9964, three runs | at equal runners |
|---|---|---|---|
| `change filter`: checkout | 71 s | 16, 18, 20 s | (the network's) |
| `change filter`: classify | 28 s | 14, 11, 17 s | |
| lint: gates (the yardstick) | 276 s | 201, 222, 230 s | |
| lint: rustfmt | 54 s | 30, 37, 39 s | -24%, -15%, -13% |
| lint: clippy | 568 s | 257, 223, 245 s | -38%, -51%, -48% |
| lint: rustdoc | 289 s | 174, 177, 201 s | -17%, -24%, -17% |
| the lint job | 1,277 s | 723, 724, 780 s | -22%, -30%, -27% |

The local pairs said -49% for clippy, -40% for rustdoc and -63% for rustfmt.

`sym instrument`'s build takes 648 and 931 seconds with main's cache restored
and 946 and 951 without one, against 1,070 to 1,510 in seven earlier jobs. The
runner decides more than the cache does: the 931 is on one whose tests took 1.6
times as long. Its two long rows are 855 to 1,358 seconds on top.

The kernel build is 455 and 549 seconds in the runs with main's cache. That is
9985's and 10037's work and not this row's PR's. No run of 9964 has a slow-set
job, since its diff edits no test.

## Next levers

- `a-crates-unit-test-harness-waits-for-its-own-library`: topo's harness is the
  last unit of a kernel build, and need not wait for topo's library.
- `the-slow-set-job-builds-eleven-minutes-to-run-one-minute-of-tests`: no
  minutes off the median, 5% off the runners'.
- `the-corrupt-input-job-builds-topo-twice-at-release-to-run-a-few-tests`: half
  a minute, and 4%.
- `the-lint-jobs-gates-step-is-back-at-three-minutes`: nothing off the median
  after this, 2.6% of minutes, and most of a prose-only pull request's wait.

## What it should come to

Replaying the 556 runs with the local ratios of every cut above, and one that
was withdrawn (the harness's wait), gave a median of 16.3 minutes, 58% of runs
over 15 minutes and 15% fewer runner minutes. The hosted runs are less kind to
rustdoc and rustfmt than those ratios, and 9985's builds were not in the
replay, so take the number from the nightly and not from here.

## Done when

A scheduled nightly after the merge prints a median under 20 on a day whose
queue is short. The 15-minute bar is not met by this.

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

## Where a run that did work spends it (2026-12-24)

The 98 created between 12:50Z and 18:25Z that did work: 22.2 minutes at the
median. 31 ran only `lint` (10.1), and the other 67 take
26.0. Medians, minutes: 1.5 waiting for the filter's runner, 0.7 in the filter,
18.4 from there to the last job's end (1.4 of it before the first job starts),
1.1 waiting for `gate ok`'s runner.

The job that ends last is `lint` in 47 of them (5.8 minutes, nearly all of it
the gates step), `slow set` in 22 (20.3), `test (kernel)` in 16 (12.2) and the
mesh budget meter in 5, which waits 12.5 for a runner. By runner minutes: slow
set 22%, lint 19%, kernel tests 18%, mesh budget 13%.
