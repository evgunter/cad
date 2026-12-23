---
id: the-slow-set-job-builds-eleven-minutes-to-run-one-minute-of-tests
kind: issue
title: The slow set job builds the kernel a second time, eleven minutes at the median, to run one minute of tests
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`ci.yml`'s `slow` job runs, on a runner of its own, the slow-set tests a diff
adds or edits. It is the largest single user of pull-request runner time.
P2: the lever gains runner minutes alone, costs the median 0.2 minutes, and
nothing is built on the job that would make it harder to change later.

## Measured

Completed pull-request runs of `ci.yml` created 2026-12-19 to 12-23 04:20Z (556
runs, 433 with this job), Actions jobs API:

- The job takes 14.4 minutes at the median. Its `build` step is 11.3 of them
  (p90 20.0) and its test step 1.2 (p90 20.6).
- It is 20% of all pull-request runner minutes, cancelled runs included.
- In 283 of the 433 its tests took two minutes or less, in 104 of them under
  twenty seconds. What it builds, `test (kernel)` or `test (app)` is building
  at the same moment on another runner: the same libraries at the same
  features, and in most cases the same test binaries.

## The lever, replayed

Over the same runs, on top of the cuts in
`a-pr-gate-runs-twenty-minutes-before-any-queue`:

| | running-time median (min) | runner minutes |
|---|---|---|
| that row's cuts alone | 16.3 | -15% |
| and a selection whose tests take 2 minutes or less runs in the test job | 16.5 | -20% |

So moving the small selections into the test job, which already holds their
binaries, runs every test it runs today and gives back a runner for about
eight minutes on two runs in three, for 0.2 minutes of the median. What it needs is a way
to know the size beforehand: the filter names the tests but not their times.
The nightly's junit reports have them; a committed table of times would go
stale. Not built for that reason.

Not running the slow set on a pull request at all would take the median to 15.4
and the minutes to -31%. That changes what the gate runs, so it is Ev's.
