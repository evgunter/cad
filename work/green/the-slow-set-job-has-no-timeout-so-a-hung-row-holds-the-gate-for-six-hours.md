---
id: the-slow-set-job-has-no-timeout-so-a-hung-row-holds-the-gate-for-six-hours
kind: issue
title: The hosted slow-set job has no timeout, so a row that hangs or runs for hours holds the PR's gate for GitHub's six-hour default
status: open
opened: 2026-12-19
priority: P3
cost: E
---


`.github/workflows/ci.yml:602` (`slow:`, "slow set (the tests this diff adds
or edits)") sets no `timeout-minutes` on the job, and its test step
(`ci.yml:669`) none of its own, and `.config/nextest.toml` gives the
`ci` profile no `slow-timeout` with `terminate-after` for these rows. So
a slow-set row that hangs, or that runs for hours, holds the PR's
`gate ok` until GitHub's default job limit of 360 minutes kills the job,
and the failure step then reports a cancellation, not the row.

Seen on PR 8459: its `the_lanes_record_alike_at_the_nominal_interval::zero_width_door::cut_cylinder`
and `::die_composed_tour` rows each ran over 30 minutes locally (two
lanes each; main's own single-lane rows of the two ran past 19 minutes),
and a row that runs that long is indistinguishable from a hung one until
it ends.

The fix is a bound the job states: a `timeout-minutes` on the job sized
from the slowest slow-set run on record, and a per-row
`slow-timeout = { period, terminate-after }` on the `ci` profile's
slow-set override, so a row past it is reported by name.
(BOXFINISH read-door lane)
