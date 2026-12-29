---
id: probes-wait-hours-while-pr-jobs-wait-none
kind: issue
title: Probes wait hours for one of their fifteen slots while PR jobs wait for nothing
status: open
opened: 2026-12-29
priority: P4
cost: E
---

## What

Filed by SHELL. On 2026-12-29 at 07:11Z over 40 runs of `probe.yml` were
pending, the oldest of those listed from 05:56Z, and lanes report waits of
two hours and more; two reviewers of PR 12078 cancelled theirs unrun. In
the same two hours PR jobs waited a median of 0 minutes for a runner
(`ci-busy.py queue`, n=257, p90 2 min), so runners were not short.

Two causes, read off `.github/workflows/probe.yml`:

- **Ten quick slots for every branch of every program.** Two programs had
  batches of a dozen and more out.
- **The slot is the last digit of the run number**, chosen when the run is
  made. A probe behind a three-hour one waits for that one, though another
  slot may be free. A slow probe takes a slot of its own kind, so this
  bites a quick one behind a quick one that runs long.

## What closes it

More slots while the runners are idle, or a limit for each program in
place of one for all, so that one batch does not hold up every lane. The
number belongs with the CI mode (`docs/prompts/ci-and-merging.md`,
Runners).
