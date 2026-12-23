---
id: an-intermediate-ci-mode-if-busy-mode-oscillates
kind: issue
title: If CI's busy mode oscillates, add a mode between busy and normal
status: open
opened: 2026-12-23
priority: P2
cost: M
---

The idea came up in the COINCIDE session's chat on 2026-12-23. It is not needed
while busy mode stays off, or goes on now and then. `scripts/ci-busy.py on` and
`off` point here.

**When to take it up.** Busy mode is turned on again soon after it was turned
off: agents stop conserving CI, and the queue comes back. The switch's history is
`git log origin/main -- .github/workflows/closure.yml`.

**What to propose**, as an `[ev]` PR, since it changes the "Busy mode" rule in
`memories/orchestration-model.md`:

- **A mode between busy and normal.** Agents stay mindful of their CI use, less
  strictly than in busy mode. `closure` perhaps runs again.
- **Leaving busy mode leads to it**, not straight to normal.
- **The nightly perhaps tells two quiet days apart**: one where little was asked
  of the runners, and one where nothing queued only because agents were
  conserving CI and it would have been bad otherwise. One untested way: estimate
  the runner time saved from the gates skipped on draft PRs and the `closure`
  runs switched off, and add it to what ran. Local runs that stood in for CI are
  harder to count.

**First data.** Busy mode was on from 2026-12-23T02:47Z to 06:02Z (PRs 9869 and
9924). `ci-busy.py queue` at 06:42Z: a median wait of 0 min (p90 1) over the last
hour, 12 min (p90 52) over six hours, 16 min (p90 50) over a day.

## It oscillated (2026-12-23)

Busy mode went off at 06:02Z and on again at 08:54Z (PRs 9924 and 9998). Read
from every job created 03:00Z to 09:14Z, each counted for the time it held a
runner; at most 40 ran at once.

| | runners in use, of 40 | wait of a PR job |
|---|---|---|
| busy mode's last hour (05:02Z to 06:02Z) | 34 | median 0 to 1 min |
| normal (06:02Z to 08:54Z) | 38, and 39 in its last hour | median from 0 to 15 min, p90 from 1 to 36 |

- **What holding back saved in that last hour of busy mode**: about 5 runners in
  gates not run on draft PRs, and 2 to 5 in `closure`. So about 41 to 44 would
  have been wanted. Each skipped run is priced at the mean of the runs that ran;
  the range is because some `closure` runs are skipped in normal mode too.
  Changes verified locally instead are not counted, so it is an underestimate
  there.
- **What `closure` took in normal mode**: 12% of the runner time, about 4 or 5
  runners.
- **What replaced runs took**: 59% of PR gates' runner time in normal mode went
  to runs a later push replaced, and 53% over 03:00Z to 06:02Z in busy mode. The
  habit of staying in draft had not spread in its first three hours.
