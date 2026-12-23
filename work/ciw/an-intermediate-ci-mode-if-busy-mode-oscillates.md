---
id: an-intermediate-ci-mode-if-busy-mode-oscillates
kind: issue
title: If CI's busy mode oscillates, add a mode between busy and normal
status: open
opened: 2026-12-23
priority: P4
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
